use crate::aplicacion::proyeccion_gastos::{
    construir_contexto_conversion, proyectar_gastos_efectivos, sumar_gastos_en_moneda_base,
    GastoProyectado, TasaFaltanteDto,
};
use crate::aplicacion::puertos::{ErrorRepositorio, Reloj, RepositorioLibro};
use crate::aplicacion::rango_mensual::{meses_del_rango, resolver_rango_mensual};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::EventoLibro;
use crate::dominio::movimiento::TipoMovimiento;
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaEvolucionMensual {
    pub mes_inicio: Option<String>, // "YYYY-MM"
    pub mes_fin: Option<String>,
    pub id_cuenta: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MesEvolucionDto {
    pub mes: String, // "YYYY-MM"
    pub ingresos: Option<Decimal>,
    pub gastos: Option<Decimal>,
    pub neto: Option<Decimal>,
    pub tasas_faltantes: Vec<TasaFaltanteDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InformeEvolucionMensualDto {
    pub fecha_inicio: NaiveDate,
    pub fecha_fin: NaiveDate,
    pub moneda_base: String,
    pub puntos: Vec<MesEvolucionDto>,
}

#[derive(Debug)]
pub enum ErrorEvolucionMensual {
    Validacion(ErrorDominio),
    Repositorio(ErrorRepositorio),
}

impl From<ErrorDominio> for ErrorEvolucionMensual {
    fn from(e: ErrorDominio) -> Self {
        Self::Validacion(e)
    }
}

impl From<ErrorRepositorio> for ErrorEvolucionMensual {
    fn from(e: ErrorRepositorio) -> Self {
        Self::Repositorio(e)
    }
}

fn proyectar_ingresos_efectivos(eventos: &[EventoLibro]) -> Vec<GastoProyectado> {
    let mut por_id: HashMap<String, GastoProyectado> = HashMap::new();
    let mut orden_ids: Vec<String> = Vec::new();
    let mut ids_eventos_vistos = HashSet::new();

    for evento in EventoLibro::ordenar_determinista(eventos) {
        if !ids_eventos_vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::MovimientoRegistrado { datos, .. } => {
                if datos.tipo == TipoMovimiento::Ingreso {
                    let id_categoria = datos
                        .categoria
                        .as_ref()
                        .map(|c| c.id.clone())
                        .unwrap_or_else(|| "sin_categoria".to_string());
                    orden_ids.push(datos.id_movimiento.clone());
                    por_id.insert(
                        datos.id_movimiento.clone(),
                        GastoProyectado {
                            id_cuenta: datos.id_cuenta.clone(),
                            id_categoria,
                            monto: datos.monto,
                            fecha: datos.fecha,
                        },
                    );
                }
            }
            EventoLibro::MovimientoCorregido { datos, .. } => {
                if let Some(original) = por_id.get_mut(&datos.id_movimiento_original) {
                    original.monto = datos.monto_nuevo;
                }
            }
            _ => {}
        }
    }

    orden_ids
        .into_iter()
        .filter_map(|id| por_id.remove(&id))
        .collect()
}

pub fn consultar_evolucion_mensual(
    repo: &dyn RepositorioLibro,
    reloj: &dyn Reloj,
    entrada: EntradaEvolucionMensual,
) -> Result<InformeEvolucionMensualDto, ErrorEvolucionMensual> {
    let hoy = reloj.ahora().date_naive();
    let (fecha_inicio, fecha_fin) = resolver_rango_mensual(
        entrada.mes_inicio.as_deref(),
        entrada.mes_fin.as_deref(),
        hoy,
    )?;

    let filtro_cuenta = entrada
        .id_cuenta
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let eventos = repo.listar_eventos()?;

    // Paso 1 y 2: proyecciones
    let gastos = proyectar_gastos_efectivos(&eventos);
    let ingresos = proyectar_ingresos_efectivos(&eventos);

    // Paso 3: contexto de conversión (moneda base y tasas)
    let contexto = construir_contexto_conversion(&eventos)?;

    // Paso 4: filtrar por rango y cuenta
    let gastos_filtrados: Vec<&GastoProyectado> = gastos
        .iter()
        .filter(|g| {
            g.fecha >= fecha_inicio
                && g.fecha <= fecha_fin
                && filtro_cuenta.is_none_or(|cta| g.id_cuenta == cta)
        })
        .collect();
    let ingresos_filtrados: Vec<&GastoProyectado> = ingresos
        .iter()
        .filter(|i| {
            i.fecha >= fecha_inicio
                && i.fecha <= fecha_fin
                && filtro_cuenta.is_none_or(|cta| i.id_cuenta == cta)
        })
        .collect();

    // Paso 5: lista de meses del rango
    let meses = meses_del_rango(fecha_inicio, fecha_fin);

    // Paso 6: agrupar en una sola pasada por (año, mes)
    let mut gastos_por_mes: BTreeMap<(i32, u32), Vec<&GastoProyectado>> = BTreeMap::new();
    for gasto in gastos_filtrados {
        let clave = (gasto.fecha.year(), gasto.fecha.month());
        gastos_por_mes.entry(clave).or_default().push(gasto);
    }

    let mut ingresos_por_mes: BTreeMap<(i32, u32), Vec<&GastoProyectado>> = BTreeMap::new();
    for ingreso in ingresos_filtrados {
        let clave = (ingreso.fecha.year(), ingreso.fecha.month());
        ingresos_por_mes.entry(clave).or_default().push(ingreso);
    }

    // Paso 7: sumar por cada mes del rango y calcular neto
    let mut resultado_meses = Vec::with_capacity(meses.len());

    for (año, mes) in meses {
        let clave = (año, mes);

        let lista_ingresos = ingresos_por_mes
            .get(&clave)
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        let (total_ingresos, mut tasas_faltantes) =
            sumar_gastos_en_moneda_base(lista_ingresos.iter().copied(), &contexto);

        let lista_gastos = gastos_por_mes
            .get(&clave)
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        let (total_gastos, faltantes_gastos) =
            sumar_gastos_en_moneda_base(lista_gastos.iter().copied(), &contexto);

        for falta in faltantes_gastos {
            if !tasas_faltantes.contains(&falta) {
                tasas_faltantes.push(falta);
            }
        }

        let neto = match (total_ingresos, total_gastos) {
            (Some(ing), Some(gas)) => Some(ing - gas),
            _ => None,
        };

        resultado_meses.push(MesEvolucionDto {
            mes: format!("{:04}-{:02}", año, mes),
            ingresos: total_ingresos,
            gastos: total_gastos,
            neto,
            tasas_faltantes,
        });
    }

    // Paso 8: armar y devolver el informe
    Ok(InformeEvolucionMensualDto {
        fecha_inicio,
        fecha_fin,
        moneda_base: contexto.moneda_base.to_string(),
        puntos: resultado_meses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::evento::{
        DatosGastoDeGrupoAplicado, DatosMovimientoCorregido, DatosMovimientoRegistrado,
        DatosTasaRegistrada,
    };
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::dominio::tasa_cambio::ParMonedas;
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;
    use chrono::{DateTime, TimeZone, Utc};

    // ---------- Ayudantes (no son pruebas, solo evitan repetir código) ----------

    // Reloj falso: siempre dice que "hoy" es 2026-12-20.
    struct RelojFijo(DateTime<Utc>);
    impl Reloj for RelojFijo {
        fn ahora(&self) -> DateTime<Utc> {
            self.0
        }
    }

    fn reloj() -> RelojFijo {
        RelojFijo(
            Utc.with_ymd_and_hms(2026, 12, 20, 12, 0, 0)
                .single()
                .unwrap(),
        )
    }

    fn d(anio: i32, mes: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
    }

    // Decimal::new(1050, 2) es 10.50: "1050 con 2 decimales".
    fn dec(centavos: i64) -> Decimal {
        Decimal::new(centavos, 2)
    }

    fn momento(mes: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, mes, 1, 0, 0, 0)
            .single()
            .unwrap()
    }

    fn mov(
        id: &str,
        cuenta: &str,
        tipo: TipoMovimiento,
        centavos: i64,
        moneda: CodigoMoneda,
        fecha: NaiveDate,
    ) -> EventoLibro {
        EventoLibro::nuevo_movimiento_registrado(
            format!("evt-{id}"),
            momento(1),
            "disp-a",
            DatosMovimientoRegistrado {
                id_movimiento: id.to_string(),
                id_cuenta: cuenta.to_string(),
                tipo,
                monto: Monto::new(dec(centavos), moneda),
                categoria: None,
                fecha,
                descripcion: "prueba".to_string(),
            },
        )
    }

    fn gasto(id: &str, cuenta: &str, centavos: i64, fecha: NaiveDate) -> EventoLibro {
        mov(
            id,
            cuenta,
            TipoMovimiento::Gasto,
            centavos,
            CodigoMoneda::USD,
            fecha,
        )
    }

    fn ingreso(id: &str, cuenta: &str, centavos: i64, fecha: NaiveDate) -> EventoLibro {
        mov(
            id,
            cuenta,
            TipoMovimiento::Ingreso,
            centavos,
            CodigoMoneda::USD,
            fecha,
        )
    }

    fn repo_con(eventos: Vec<EventoLibro>) -> RepositorioLibroEnMemoria {
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        for e in eventos {
            repo.guardar(e).unwrap();
        }
        repo
    }

    fn entrada(
        inicio: Option<&str>,
        fin: Option<&str>,
        cuenta: Option<&str>,
    ) -> EntradaEvolucionMensual {
        EntradaEvolucionMensual {
            mes_inicio: inicio.map(String::from),
            mes_fin: fin.map(String::from),
            id_cuenta: cuenta.map(String::from),
        }
    }

    // Busca un mes por su texto "YYYY-MM" dentro del informe.
    fn mes<'a>(informe: &'a InformeEvolucionMensualDto, ym: &str) -> &'a MesEvolucionDto {
        informe.puntos.iter().find(|m| m.mes == ym).unwrap()
    }

    // Consulta de enero a marzo de 2026 (rango fijo para varias pruebas).
    fn consultar_q1(
        repo: &RepositorioLibroEnMemoria,
        cuenta: Option<&str>,
    ) -> InformeEvolucionMensualDto {
        consultar_evolucion_mensual(
            repo,
            &reloj(),
            entrada(Some("2026-01"), Some("2026-03"), cuenta),
        )
        .unwrap()
    }

    // ---------- Pruebas de contrato y rango mensual ----------

    #[test]
    fn contrato_ipc_devuelve_puntos_y_cierra_el_mes_actual_en_hoy() {
        let hoy = Utc
            .with_ymd_and_hms(2026, 12, 8, 12, 0, 0)
            .single()
            .unwrap();
        let reloj = RelojFijo(hoy);
        let repo = RepositorioLibroEnMemoria::nuevo();

        let entrada = serde_json::from_value(serde_json::json!({
            "mes_inicio": "2026-12",
            "mes_fin": "2026-12",
            "id_cuenta": null
        }))
        .unwrap();
        let informe = consultar_evolucion_mensual(&repo, &reloj, entrada).unwrap();

        assert_eq!(informe.fecha_fin, hoy.date_naive());
        assert_eq!(informe.puntos.len(), 1);
        assert_eq!(informe.puntos[0].mes, "2026-12");
        let json = serde_json::to_value(informe).unwrap();
        assert!(json.get("puntos").is_some());
        assert!(json.get("meses").is_none());
    }

    #[test]
    fn meses_del_rango_cruza_el_anio() {
        let meses = meses_del_rango(d(2025, 11, 15), d(2026, 2, 3));
        assert_eq!(meses, vec![(2025, 11), (2025, 12), (2026, 1), (2026, 2)]);
    }

    // ---------- Pruebas del caso de uso ----------

    #[test]
    fn un_mes_con_ingresos_y_gastos_calcula_neto() {
        let repo = repo_con(vec![
            ingreso("i1", "cta-1", 100000, d(2026, 1, 5)), // 1000.00
            gasto("g1", "cta-1", 25000, d(2026, 1, 10)),   // 250.00
            gasto("g2", "cta-1", 5050, d(2026, 1, 20)),    // 50.50
        ]);
        let informe = consultar_q1(&repo, None);
        let enero = mes(&informe, "2026-01");

        assert_eq!(enero.ingresos, Some(dec(100000)));
        assert_eq!(enero.gastos, Some(dec(30050)));
        assert_eq!(enero.neto, Some(dec(69950)));
        assert!(enero.tasas_faltantes.is_empty());
        assert_eq!(informe.moneda_base, "USD");
    }

    #[test]
    fn meses_sin_movimientos_aparecen_en_cero() {
        let repo = repo_con(vec![gasto("g1", "cta-1", 1000, d(2026, 1, 5))]);
        let informe = consultar_q1(&repo, None);

        assert_eq!(informe.puntos.len(), 3);
        let feb = mes(&informe, "2026-02");
        assert_eq!(feb.ingresos, Some(Decimal::ZERO));
        assert_eq!(feb.gastos, Some(Decimal::ZERO));
        assert_eq!(feb.neto, Some(Decimal::ZERO));
    }

    #[test]
    fn libro_vacio_devuelve_doce_meses_por_defecto() {
        let repo = repo_con(vec![]);
        let informe =
            consultar_evolucion_mensual(&repo, &reloj(), entrada(None, None, None)).unwrap();

        assert_eq!(informe.puntos.len(), 12);
        assert_eq!(informe.puntos.first().unwrap().mes, "2026-01");
        assert_eq!(informe.puntos.last().unwrap().mes, "2026-12");
    }

    #[test]
    fn convierte_a_moneda_base_con_la_tasa_vigente() {
        let tasa = EventoLibro::nuevo_tasa_registrada(
            "evt-tasa",
            momento(1),
            "disp-a",
            DatosTasaRegistrada {
                par_monedas: ParMonedas::nuevo(CodigoMoneda::EUR, CodigoMoneda::USD).unwrap(),
                valor: Decimal::new(110, 2), // 1 EUR = 1.10 USD
                fecha: d(2026, 1, 1),
                fuente: "prueba".to_string(),
            },
        );
        let repo = repo_con(vec![
            tasa,
            mov(
                "g1",
                "cta-1",
                TipoMovimiento::Gasto,
                10000,
                CodigoMoneda::EUR,
                d(2026, 2, 10),
            ),
        ]);
        let informe = consultar_q1(&repo, None);

        // 100.00 EUR * 1.10 = 110.00 USD
        assert_eq!(mes(&informe, "2026-02").gastos, Some(dec(11000)));
    }

    #[test]
    fn tasa_faltante_marca_solo_ese_mes_sin_valor_parcial() {
        let repo = repo_con(vec![
            gasto("g1", "cta-1", 5000, d(2026, 2, 10)), // USD, sin problema
            mov(
                "g2",
                "cta-1",
                TipoMovimiento::Gasto,
                7000,
                CodigoMoneda::EUR,
                d(2026, 3, 10),
            ),
            ingreso("i1", "cta-1", 90000, d(2026, 3, 1)),
        ]);
        let informe = consultar_q1(&repo, None);

        let marzo = mes(&informe, "2026-03");
        assert_eq!(marzo.gastos, None);
        assert_eq!(marzo.neto, None); // no se inventa un neto
        assert_eq!(marzo.ingresos, Some(dec(90000))); // los ingresos sí se calcularon
        assert_eq!(marzo.tasas_faltantes.len(), 1);
        assert_eq!(marzo.tasas_faltantes[0].moneda_origen, "EUR");
        assert_eq!(marzo.tasas_faltantes[0].moneda_destino, "USD");
        assert_eq!(marzo.tasas_faltantes[0].fecha, d(2026, 3, 10));

        // Febrero no se contamina.
        let feb = mes(&informe, "2026-02");
        assert_eq!(feb.gastos, Some(dec(5000)));
        assert!(feb.tasas_faltantes.is_empty());
    }

    #[test]
    fn ajuste_reemplaza_el_monto_de_un_gasto_y_de_un_ingreso() {
        let ajuste = |id: &str, original: &str, antes: i64, despues: i64| {
            EventoLibro::nuevo_movimiento_corregido(
                format!("evt-{id}"),
                momento(6),
                "disp-a",
                DatosMovimientoCorregido {
                    id_ajuste: id.to_string(),
                    id_cuenta: "cta-1".to_string(),
                    id_movimiento_original: original.to_string(),
                    monto_ajuste: Monto::new(dec(despues - antes), CodigoMoneda::USD),
                    monto_original: Monto::new(dec(antes), CodigoMoneda::USD),
                    monto_nuevo: Monto::new(dec(despues), CodigoMoneda::USD),
                    fecha: d(2026, 6, 1),
                    descripcion: "ajuste".to_string(),
                },
            )
        };
        let repo = repo_con(vec![
            gasto("g1", "cta-1", 10000, d(2026, 1, 10)),
            ingreso("i1", "cta-1", 50000, d(2026, 1, 12)),
            ajuste("aj-g", "g1", 10000, 8000),  // gasto 100 -> 80
            ajuste("aj-i", "i1", 50000, 45000), // ingreso 500 -> 450
        ]);
        let informe = consultar_q1(&repo, None);
        let enero = mes(&informe, "2026-01");

        assert_eq!(enero.gastos, Some(dec(8000)));
        assert_eq!(enero.ingresos, Some(dec(45000)));
        assert_eq!(enero.neto, Some(dec(37000)));
    }

    #[test]
    fn incluye_partes_de_gastos_de_grupo() {
        let parte = EventoLibro::nuevo_gasto_de_grupo_aplicado(
            momento(3),
            "disp-a",
            DatosGastoDeGrupoAplicado {
                id_evento_servidor: "srv-1".to_string(),
                id_movimiento: "mov-grupo-1".to_string(),
                id_cuenta: "cta-1".to_string(),
                grupo_id: "grupo-1".to_string(),
                nombre_grupo: "Viaje".to_string(),
                gasto_id: "gasto-1".to_string(),
                concepto: "Cena".to_string(),
                monto: Monto::new(dec(3000), CodigoMoneda::USD),
                fecha: Utc
                    .with_ymd_and_hms(2026, 3, 10, 12, 0, 0)
                    .single()
                    .unwrap(),
            },
        )
        .unwrap();
        let repo = repo_con(vec![parte]);
        let informe = consultar_q1(&repo, None);

        assert_eq!(mes(&informe, "2026-03").gastos, Some(dec(3000)));
    }

    #[test]
    fn filtro_por_cuenta_solo_suma_esa_cuenta() {
        let repo = repo_con(vec![
            gasto("g1", "cta-1", 1000, d(2026, 1, 5)),
            gasto("g2", "cta-2", 9000, d(2026, 1, 6)),
            ingreso("i1", "cta-2", 20000, d(2026, 1, 7)),
        ]);
        let informe = consultar_q1(&repo, Some("cta-1"));
        let enero = mes(&informe, "2026-01");

        assert_eq!(enero.gastos, Some(dec(1000)));
        assert_eq!(enero.ingresos, Some(Decimal::ZERO));
    }

    #[test]
    fn movimientos_fuera_del_rango_no_cuentan() {
        let repo = repo_con(vec![
            gasto("g1", "cta-1", 1000, d(2025, 12, 31)), // antes
            gasto("g2", "cta-1", 2000, d(2026, 2, 10)),  // dentro
            gasto("g3", "cta-1", 4000, d(2026, 4, 1)),   // después
        ]);
        let informe = consultar_q1(&repo, None);

        let total: Decimal = informe.puntos.iter().filter_map(|m| m.gastos).sum();
        assert_eq!(total, dec(2000));
    }

    #[test]
    fn el_31_de_enero_y_el_1_de_febrero_caen_en_meses_distintos() {
        let repo = repo_con(vec![
            gasto("g1", "cta-1", 1000, d(2026, 1, 31)),
            gasto("g2", "cta-1", 2000, d(2026, 2, 1)),
        ]);
        let informe = consultar_q1(&repo, None);

        assert_eq!(mes(&informe, "2026-01").gastos, Some(dec(1000)));
        assert_eq!(mes(&informe, "2026-02").gastos, Some(dec(2000)));
    }

    #[test]
    fn la_suma_decimal_es_exacta() {
        let repo = repo_con(vec![
            gasto("g1", "cta-1", 10, d(2026, 1, 5)), // 0.10
            gasto("g2", "cta-1", 20, d(2026, 1, 6)), // 0.20
        ]);
        let informe = consultar_q1(&repo, None);

        assert_eq!(mes(&informe, "2026-01").gastos, Some(Decimal::new(3, 1))); // 0.3
    }

    #[test]
    fn rango_invertido_da_error_legible() {
        let repo = repo_con(vec![]);
        let resultado = consultar_evolucion_mensual(
            &repo,
            &reloj(),
            entrada(Some("2026-05"), Some("2026-01"), None),
        );

        let Err(ErrorEvolucionMensual::Validacion(e)) = resultado else {
            panic!("se esperaba un error de validación");
        };
        assert_eq!(e.campo, "mes_inicio");
        assert!(!e.mensaje.contains("INV-"));
        assert!(!e.mensaje.contains("RF-"));
    }

    #[test]
    fn fecha_con_formato_invalido_da_error() {
        let repo = repo_con(vec![]);
        let resultado =
            consultar_evolucion_mensual(&repo, &reloj(), entrada(Some("01/2026"), None, None));

        let Err(ErrorEvolucionMensual::Validacion(e)) = resultado else {
            panic!("se esperaba un error de validación");
        };
        assert_eq!(e.campo, "mes_inicio");
    }
}
