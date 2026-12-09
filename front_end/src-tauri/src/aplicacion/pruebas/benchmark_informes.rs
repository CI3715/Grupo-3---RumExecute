use std::time::{Duration, Instant};

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;

use crate::aplicacion::consultar_evolucion_mensual::{
    consultar_evolucion_mensual, EntradaEvolucionMensual,
};
use crate::aplicacion::consultar_evolucion_patrimonio::{
    consultar_evolucion_patrimonio, EntradaEvolucionPatrimonio,
};
use crate::aplicacion::consultar_gasto_por_categoria::{
    consultar_gasto_por_categoria, EntradaInformeGastoCategoria,
};
use crate::aplicacion::puertos::{ErrorRepositorio, Reloj, RepositorioLibro};
use crate::dominio::categoria::{Categoria, TipoCategoria};
use crate::dominio::cuenta::TipoCuenta;
use crate::dominio::evento::{
    DatosCategoriaCreada, DatosCuentaCreada, DatosGastoDeGrupoAplicado, DatosMovimientoCorregido,
    DatosMovimientoRegistrado, DatosTasaRegistrada, EventoLibro,
};
use crate::dominio::moneda::CodigoMoneda;
use crate::dominio::monto::Monto;
use crate::dominio::movimiento::TipoMovimiento;
use crate::dominio::tasa_cambio::ParMonedas;

struct RelojFijo(DateTime<Utc>);

impl Reloj for RelojFijo {
    fn ahora(&self) -> DateTime<Utc> {
        self.0
    }
}

/// Adaptador en memoria para benchmarks de carga masiva (evita el chequeo O(n²) por inserción).
struct RepositorioBenchmark {
    eventos: Vec<EventoLibro>,
}

impl RepositorioBenchmark {
    fn con_eventos(eventos: Vec<EventoLibro>) -> Self {
        Self { eventos }
    }
}

impl RepositorioLibro for RepositorioBenchmark {
    fn guardar(&mut self, evento: EventoLibro) -> Result<(), ErrorRepositorio> {
        self.eventos.push(evento);
        Ok(())
    }

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorRepositorio> {
        Ok(self.eventos.clone())
    }

    fn dispositivo_id(&self) -> Result<String, ErrorRepositorio> {
        Ok("disp-bench".to_string())
    }
}

fn instante(anio: i32, mes: u32, dia: u32, seg: u32) -> DateTime<Utc> {
    let hora = (seg / 3600) % 24;
    let minuto = (seg / 60) % 60;
    let segundo = seg % 60;
    Utc.with_ymd_and_hms(anio, mes, dia, hora, minuto, segundo)
        .single()
        .unwrap()
}

/// Generador determinista de un libro con `cantidad_movimientos` repartidos en 13 meses (2025-12 a 2026-12).
/// Mezcla dos monedas (USD y EUR), gastos, ingresos, ajustes y partes de gastos de grupo.
pub(crate) fn generar_libro_determinista(cantidad_movimientos: usize) -> Vec<EventoLibro> {
    let mut eventos = Vec::with_capacity(cantidad_movimientos + 64);

    // 1. Dos cuentas en monedas distintas
    eventos.push(EventoLibro::nuevo_cuenta_creada(
        "bench-cta-usd",
        instante(2025, 11, 1, 0),
        "disp-bench",
        DatosCuentaCreada {
            id_cuenta: "cta-usd".to_string(),
            nombre: "Banco USD".to_string(),
            tipo: TipoCuenta::Banco,
            moneda: CodigoMoneda::USD,
            saldo_inicial: Monto::new(Decimal::new(1000000, 2), CodigoMoneda::USD),
        },
    ));
    eventos.push(EventoLibro::nuevo_cuenta_creada(
        "bench-cta-eur",
        instante(2025, 11, 1, 1),
        "disp-bench",
        DatosCuentaCreada {
            id_cuenta: "cta-eur".to_string(),
            nombre: "Banco EUR".to_string(),
            tipo: TipoCuenta::Banco,
            moneda: CodigoMoneda::EUR,
            saldo_inicial: Monto::new(Decimal::new(500000, 2), CodigoMoneda::EUR),
        },
    ));

    // 2. Tasas EUR -> USD vigentes para los 13 meses (2025-12 a 2026-12)
    let par_eur_usd = ParMonedas::nuevo(CodigoMoneda::EUR, CodigoMoneda::USD).unwrap();
    for m in 0..13u32 {
        let (anio, mes) = if m == 0 { (2025, 12) } else { (2026, m) };
        let valor = Decimal::new(105 + (m as i64 % 6), 2); // entre 1.05 y 1.10
        eventos.push(EventoLibro::nuevo_tasa_registrada(
            format!("bench-tasa-{anio}-{mes:02}"),
            instante(anio, mes, 1, 0),
            "disp-bench",
            DatosTasaRegistrada {
                par_monedas: par_eur_usd,
                valor,
                fecha: NaiveDate::from_ymd_opt(anio, mes, 1).unwrap(),
                fuente: "benchmark".to_string(),
            },
        ));
    }

    // 3. Una subcategoría para ejercitar desglose jerárquico
    eventos.push(EventoLibro::nuevo_categoria_creada(
        "bench-sub-cafe",
        instante(2025, 11, 2, 0),
        "disp-bench",
        DatosCategoriaCreada {
            id_categoria: "sub_cafe".to_string(),
            nombre: "Café".to_string(),
            tipo: TipoCategoria::Gasto,
            id_padre: Some("alimentacion".to_string()),
        },
    ));

    let cat_alim = Categoria {
        id: "alimentacion".to_string(),
        nombre: "Alimentación".to_string(),
        tipo: TipoCategoria::Gasto,
        id_padre: None,
        archivada: false,
    };
    let cat_cafe = Categoria {
        id: "sub_cafe".to_string(),
        nombre: "Café".to_string(),
        tipo: TipoCategoria::Gasto,
        id_padre: Some("alimentacion".to_string()),
        archivada: false,
    };
    let cat_transp = Categoria {
        id: "transporte".to_string(),
        nombre: "Transporte".to_string(),
        tipo: TipoCategoria::Gasto,
        id_padre: None,
        archivada: false,
    };
    let cat_salario = Categoria {
        id: "salario".to_string(),
        nombre: "Salario".to_string(),
        tipo: TipoCategoria::Ingreso,
        id_padre: None,
        archivada: false,
    };

    // 4. Movimientos deterministas repartidos en 13 meses (2025-12 a 2026-12)
    for i in 0..cantidad_movimientos {
        let mes_idx = (i % 13) as u32;
        let (anio, mes) = if mes_idx == 0 {
            (2025, 12)
        } else {
            (2026, mes_idx)
        };
        let dia = (i % 28) as u32 + 1;
        let fecha = NaiveDate::from_ymd_opt(anio, mes, dia).unwrap();
        let momento = instante(anio, mes, dia, (i % 86400) as u32);

        let en_eur = i % 5 == 0;
        let (id_cuenta, moneda) = if en_eur {
            ("cta-eur", CodigoMoneda::EUR)
        } else {
            ("cta-usd", CodigoMoneda::USD)
        };

        let centavos = ((i % 250) as i64 + 1) * 100; // entre 1.00 y 250.00
        let monto = Monto::new(Decimal::new(centavos, 2), moneda);

        if i % 20 == 19 {
            // Parte de gasto de grupo
            eventos.push(
                EventoLibro::nuevo_gasto_de_grupo_aplicado(
                    momento,
                    "disp-bench",
                    DatosGastoDeGrupoAplicado {
                        id_evento_servidor: format!("srv-{i}"),
                        id_movimiento: format!("mov-grp-{i}"),
                        id_cuenta: id_cuenta.to_string(),
                        grupo_id: "grp-1".to_string(),
                        nombre_grupo: "Grupo Bench".to_string(),
                        gasto_id: format!("gasto-{i}"),
                        concepto: "Cena".to_string(),
                        monto,
                        fecha: momento,
                    },
                )
                .unwrap(),
            );
        } else {
            let es_ingreso = i % 4 == 0;
            let (tipo, categoria) = if es_ingreso {
                (TipoMovimiento::Ingreso, Some(cat_salario.clone()))
            } else {
                let cat = match i % 3 {
                    0 => cat_alim.clone(),
                    1 => cat_cafe.clone(),
                    _ => cat_transp.clone(),
                };
                (TipoMovimiento::Gasto, Some(cat))
            };

            let id_mov = format!("mov-{i}");
            eventos.push(EventoLibro::nuevo_movimiento_registrado(
                format!("evt-{i}"),
                momento,
                "disp-bench",
                DatosMovimientoRegistrado {
                    id_movimiento: id_mov.clone(),
                    id_cuenta: id_cuenta.to_string(),
                    tipo,
                    monto,
                    categoria,
                    fecha,
                    descripcion: "movimiento benchmark".to_string(),
                },
            ));

            // Cada 50 movimientos agregamos un ajuste que corrige el monto
            if i % 50 == 10 {
                let nuevo_monto = Monto::new(Decimal::new(centavos + 500, 2), moneda);
                let delta = Monto::new(Decimal::new(500, 2), moneda);
                eventos.push(EventoLibro::nuevo_movimiento_corregido(
                    format!("evt-aju-{i}"),
                    instante(anio, mes, dia, ((i + 1) % 86400) as u32),
                    "disp-bench",
                    DatosMovimientoCorregido {
                        id_ajuste: format!("aju-{i}"),
                        id_cuenta: id_cuenta.to_string(),
                        id_movimiento_original: id_mov,
                        monto_ajuste: delta,
                        monto_original: monto,
                        monto_nuevo: nuevo_monto,
                        fecha,
                        descripcion: "ajuste benchmark".to_string(),
                    },
                ));
            }
        }
    }

    eventos
}

#[test]
fn benchmark_informes_un_anio_con_50000_movimientos() {
    let eventos = generar_libro_determinista(50_000);
    let repo = RepositorioBenchmark::con_eventos(eventos);
    let reloj = RelojFijo(instante(2026, 12, 31, 43200));

    // 1. Evolución mensual (12 meses: 2026-01 a 2026-12)
    let inicio_em = Instant::now();
    let em = consultar_evolucion_mensual(
        &repo,
        &reloj,
        EntradaEvolucionMensual {
            mes_inicio: Some("2026-01".to_string()),
            mes_fin: Some("2026-12".to_string()),
            id_cuenta: None,
        },
    )
    .unwrap();
    let duracion_em = inicio_em.elapsed();
    assert_eq!(em.puntos.len(), 12);
    assert!(em.puntos.iter().all(|p| p.neto.is_some()));

    // 2. Gasto por categoría (1 año completo)
    let inicio_gc = Instant::now();
    let gc = consultar_gasto_por_categoria(
        &repo,
        &reloj,
        EntradaInformeGastoCategoria {
            fecha_inicio: Some("2026-01-01".to_string()),
            fecha_fin: Some("2026-12-31".to_string()),
            id_cuenta: None,
        },
    )
    .unwrap();
    let duracion_gc = inicio_gc.elapsed();
    assert!(gc.total_general.is_some());
    assert!(!gc.categorias.is_empty());

    // 3. Evolución y composición de patrimonio (12 meses)
    let inicio_pat = Instant::now();
    let pat = consultar_evolucion_patrimonio(
        &repo,
        &reloj,
        EntradaEvolucionPatrimonio {
            mes_inicio: Some("2026-01".to_string()),
            mes_fin: Some("2026-12".to_string()),
            id_cuenta: None,
        },
    )
    .unwrap();
    let duracion_pat = inicio_pat.elapsed();
    assert_eq!(pat.puntos.len(), 12);

    // En modo release (cargo test --release) exigimos < 1 segundo por informe (RNF-09).
    // En debug Rust no optimiza iteradores/decimales y puede tardar varios segundos.
    if !cfg!(debug_assertions) {
        assert!(
            duracion_em < Duration::from_secs(1),
            "Evolución mensual tardó {:?} (> 1s)",
            duracion_em
        );
        assert!(
            duracion_gc < Duration::from_secs(1),
            "Gasto por categoría tardó {:?} (> 1s)",
            duracion_gc
        );
        assert!(
            duracion_pat < Duration::from_secs(1),
            "Evolución de patrimonio tardó {:?} (> 1s)",
            duracion_pat
        );
    }
}
