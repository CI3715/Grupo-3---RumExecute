use chrono::{Datelike, Duration, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::aplicacion::presupuestos::{
    calcular_porcentaje_redondeado, proyectar_presupuestos_para_mes,
};
use crate::aplicacion::proyeccion_categorias::proyectar_categorias;
use crate::aplicacion::proyeccion_gastos::{
    construir_contexto_conversion, proyectar_gastos_efectivos, sumar_gastos_en_moneda,
    sumar_gastos_en_moneda_base, GastoProyectado, TasaFaltanteDto,
};
use crate::aplicacion::puertos::{ErrorRepositorio, Reloj, RepositorioLibro};
use crate::dominio::categoria::{esta_archivada, Categoria};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::monto::Monto;
use crate::dominio::presupuesto::EstadoPresupuesto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaInformeGastoCategoria {
    /// Formato `YYYY-MM-DD`. Por defecto, primer día del mes en curso.
    pub fecha_inicio: Option<String>,
    /// Formato `YYYY-MM-DD`. Por defecto, último día del mes en curso.
    pub fecha_fin: Option<String>,
    /// Filtro opcional por identificador de cuenta personal.
    pub id_cuenta: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GastoPorSubcategoriaDto {
    pub id_categoria: String,
    pub nombre: String,
    pub archivada: bool,
    pub total: Option<Decimal>,
    pub presupuesto_limite: Option<Decimal>,
    pub presupuesto_moneda: Option<String>,
    pub estado_presupuesto: Option<EstadoPresupuesto>,
    pub porcentaje_consumido: Option<i64>,
    pub tasas_faltantes: Vec<TasaFaltanteDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GastoPorCategoriaDto {
    pub id_categoria: String,
    pub nombre: String,
    pub archivada: bool,
    pub total: Option<Decimal>,
    pub presupuesto_limite: Option<Decimal>,
    pub presupuesto_moneda: Option<String>,
    pub umbral_porcentaje: Option<u8>,
    pub estado_presupuesto: Option<EstadoPresupuesto>,
    pub porcentaje_consumido: Option<i64>,
    pub tasas_faltantes: Vec<TasaFaltanteDto>,
    pub subcategorias: Vec<GastoPorSubcategoriaDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InformeGastoCategoriaDto {
    pub fecha_inicio: NaiveDate,
    pub fecha_fin: NaiveDate,
    pub moneda_base: String,
    pub total_general: Option<Decimal>,
    pub tasas_faltantes: Vec<TasaFaltanteDto>,
    pub categorias: Vec<GastoPorCategoriaDto>,
}

#[derive(Debug)]
pub enum ErrorInformeGastoCategoria {
    Validacion(ErrorDominio),
    Repositorio(ErrorRepositorio),
}

impl From<ErrorDominio> for ErrorInformeGastoCategoria {
    fn from(e: ErrorDominio) -> Self {
        Self::Validacion(e)
    }
}

impl From<ErrorRepositorio> for ErrorInformeGastoCategoria {
    fn from(e: ErrorRepositorio) -> Self {
        Self::Repositorio(e)
    }
}

fn rango_mes_actual(hoy: NaiveDate) -> (NaiveDate, NaiveDate) {
    let inicio = NaiveDate::from_ymd_opt(hoy.year(), hoy.month(), 1).unwrap_or(hoy);
    let primer_dia_siguiente = if hoy.month() == 12 {
        NaiveDate::from_ymd_opt(hoy.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(hoy.year(), hoy.month() + 1, 1)
    }
    .unwrap_or(hoy);
    let fin = primer_dia_siguiente - Duration::days(1);
    (inicio, fin)
}

pub(crate) fn parsear_fecha_rango(valor: &str, campo: &str) -> Result<NaiveDate, ErrorDominio> {
    NaiveDate::parse_from_str(valor.trim(), "%Y-%m-%d").map_err(|_| {
        ErrorDominio::new(
            campo,
            "La fecha debe tener el formato YYYY-MM-DD y ser válida.",
        )
    })
}

pub fn consultar_gasto_por_categoria(
    repo: &dyn RepositorioLibro,
    reloj: &dyn Reloj,
    entrada: EntradaInformeGastoCategoria,
) -> Result<InformeGastoCategoriaDto, ErrorInformeGastoCategoria> {
    let ahora = reloj.ahora().date_naive();
    let (inicio_defecto, fin_defecto) = rango_mes_actual(ahora);

    let fecha_inicio = match entrada.fecha_inicio.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(f) => parsear_fecha_rango(f, "fecha_inicio")?,
        None => inicio_defecto,
    };
    let fecha_fin = match entrada.fecha_fin.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(f) => parsear_fecha_rango(f, "fecha_fin")?,
        None => fin_defecto,
    };

    if fecha_inicio > fecha_fin {
        return Err(ErrorDominio::new(
            "fecha_inicio",
            "La fecha de inicio no puede ser posterior a la fecha final.",
        )
        .into());
    }

    let filtro_cuenta = entrada
        .id_cuenta
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let eventos = repo.listar_eventos()?;
    let categorias = proyectar_categorias(&eventos);
    let gastos = proyectar_gastos_efectivos(&eventos);
    let contexto = construir_contexto_conversion(&eventos)?;
    let mes_ref = NaiveDate::from_ymd_opt(fecha_fin.year(), fecha_fin.month(), 1).unwrap_or(fecha_fin);
    let presupuestos = proyectar_presupuestos_para_mes(&eventos, mes_ref, &categorias);

    let gastos_filtrados: Vec<&GastoProyectado> = gastos
        .iter()
        .filter(|g| {
            g.fecha >= fecha_inicio
                && g.fecha <= fecha_fin
                && filtro_cuenta.is_none_or(|cta| g.id_cuenta == cta)
        })
        .collect();

    let (total_general, tasas_faltantes_global) =
        sumar_gastos_en_moneda_base(gastos_filtrados.iter().copied(), &contexto);

    let mut resultados: Vec<GastoPorCategoriaDto> = Vec::new();
    for raiz in categorias.iter().filter(|c| c.id_padre.is_none()) {
        let hijas: Vec<&Categoria> = categorias
            .iter()
            .filter(|sub| sub.id_padre.as_deref() == Some(raiz.id.as_str()))
            .collect();

        let mut ids_rama: HashSet<&str> = HashSet::new();
        ids_rama.insert(raiz.id.as_str());
        for h in &hijas {
            ids_rama.insert(h.id.as_str());
        }

        let gastos_rama: Vec<&GastoProyectado> = gastos_filtrados
            .iter()
            .copied()
            .filter(|g| ids_rama.contains(g.id_categoria.as_str()))
            .collect();

        if gastos_rama.is_empty() {
            continue;
        }

        let mut subcategorias_dto = Vec::new();
        for hija in hijas {
            let gastos_hija: Vec<&GastoProyectado> = gastos_rama
                .iter()
                .copied()
                .filter(|g| g.id_categoria == hija.id)
                .collect();
            if gastos_hija.is_empty() {
                continue;
            }
            let (total_sub, faltantes_sub) =
                sumar_gastos_en_moneda_base(gastos_hija.iter().copied(), &contexto);
            let pres_sub = presupuestos.get(&hija.id);
            let (estado_sub, pct_sub) = match pres_sub {
                Some(p) => {
                    let moneda_p = p.monto_limite.moneda;
                    let (gastado_p, _) =
                        sumar_gastos_en_moneda(gastos_hija.iter().copied(), moneda_p, &contexto);
                    match gastado_p {
                        Some(t) => (
                            p.evaluar_estado(Monto::new(t, moneda_p)).ok(),
                            Some(calcular_porcentaje_redondeado(t, p.monto_limite.cantidad)),
                        ),
                        None => (None, None),
                    }
                }
                None => (None, None),
            };

            subcategorias_dto.push(GastoPorSubcategoriaDto {
                id_categoria: hija.id.clone(),
                nombre: hija.nombre.clone(),
                archivada: esta_archivada(hija, &categorias),
                total: total_sub,
                presupuesto_limite: pres_sub.map(|p| p.monto_limite.cantidad),
                presupuesto_moneda: pres_sub.map(|p| p.monto_limite.moneda.to_string()),
                estado_presupuesto: estado_sub,
                porcentaje_consumido: pct_sub,
                tasas_faltantes: faltantes_sub,
            });
        }
        subcategorias_dto.sort_by(|a, b| a.nombre.cmp(&b.nombre));

        let (total_raiz, faltantes_raiz) =
            sumar_gastos_en_moneda_base(gastos_rama.iter().copied(), &contexto);
        let pres_raiz = presupuestos.get(&raiz.id);
        let (estado_raiz, pct_raiz) = match pres_raiz {
            Some(p) => {
                let moneda_p = p.monto_limite.moneda;
                let (gastado_p, _) =
                    sumar_gastos_en_moneda(gastos_rama.iter().copied(), moneda_p, &contexto);
                match gastado_p {
                    Some(t) => (
                        p.evaluar_estado(Monto::new(t, moneda_p)).ok(),
                        Some(calcular_porcentaje_redondeado(t, p.monto_limite.cantidad)),
                    ),
                    None => (None, None),
                }
            }
            None => (None, None),
        };

        resultados.push(GastoPorCategoriaDto {
            id_categoria: raiz.id.clone(),
            nombre: raiz.nombre.clone(),
            archivada: raiz.archivada,
            total: total_raiz,
            presupuesto_limite: pres_raiz.map(|p| p.monto_limite.cantidad),
            presupuesto_moneda: pres_raiz.map(|p| p.monto_limite.moneda.to_string()),
            umbral_porcentaje: pres_raiz.map(|p| p.umbral_porcentaje),
            estado_presupuesto: estado_raiz,
            porcentaje_consumido: pct_raiz,
            tasas_faltantes: faltantes_raiz,
            subcategorias: subcategorias_dto,
        });
    }

    resultados.sort_by(|a, b| a.nombre.cmp(&b.nombre));

    Ok(InformeGastoCategoriaDto {
        fecha_inicio,
        fecha_fin,
        moneda_base: contexto.moneda_base.to_string(),
        total_general,
        tasas_faltantes: tasas_faltantes_global,
        categorias: resultados,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aplicacion::puertos::GeneradorId;
    use crate::aplicacion::gestionar_categorias::{
        archivar_categoria, crear_subcategoria, EntradaArchivarCategoria, EntradaCrearSubcategoria,
    };
    use crate::aplicacion::presupuestos::{definir_presupuesto, EntradaDefinirPresupuesto};
    use crate::aplicacion::registrar_movimiento::{
        registrar_movimiento, EntradaRegistrarMovimiento,
    };
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::evento::{DatosCuentaCreada, EventoLibro};
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;
    use chrono::{DateTime, TimeZone, Utc};

    struct RelojFijo(DateTime<Utc>);
    impl Reloj for RelojFijo {
        fn ahora(&self) -> DateTime<Utc> {
            self.0
        }
    }

    struct IdsSecuenciales {
        contador: u32,
    }
    impl GeneradorId for IdsSecuenciales {
        fn nuevo_id(&mut self) -> String {
            self.contador += 1;
            format!("id-{:04}", self.contador)
        }
    }

    #[test]
    fn informe_filtra_por_cuenta_desglosa_subcategorias_e_incluye_archivadas() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 20, 12, 0, 0).single().unwrap());
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        let mut ids = IdsSecuenciales { contador: 0 };

        for (id, nombre) in [("cta-1", "Banco"), ("cta-2", "Efectivo")] {
            repo.guardar(EventoLibro::nuevo_cuenta_creada(
                format!("evt-{id}"),
                reloj.ahora(),
                "disp-a",
                DatosCuentaCreada {
                    id_cuenta: id.to_string(),
                    nombre: nombre.to_string(),
                    tipo: TipoCuenta::Banco,
                    moneda: CodigoMoneda::USD,
                    saldo_inicial: Monto::new(Decimal::new(50000, 2), CodigoMoneda::USD),
                },
            ))
            .unwrap();
        }

        let sub = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Café".to_string(),
            },
        )
        .unwrap();

        definir_presupuesto(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaDefinirPresupuesto {
                id_categoria: "alimentacion".to_string(),
                monto_limite: Decimal::new(100, 0),
                umbral_porcentaje: Some(80),
                mes_inicio: Some("2026-12".to_string()),
            },
        )
        .unwrap();

        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "gasto".to_string(),
                monto: "25,00".to_string(),
                categoria: sub.id.clone(),
                fecha: "2026-12-05".to_string(),
                descripcion: "Expresso".to_string(),
            },
        )
        .unwrap();

        // Otra cuenta (no entra si filtramos por cta-1)
        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-2".to_string(),
                tipo: "gasto".to_string(),
                monto: "40,00".to_string(),
                categoria: "transporte".to_string(),
                fecha: "2026-12-06".to_string(),
                descripcion: "Taxi".to_string(),
            },
        )
        .unwrap();

        // Ingreso (no debe sumarse en el informe de gastos)
        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "ingreso".to_string(),
                monto: "300,00".to_string(),
                categoria: "salario".to_string(),
                fecha: "2026-12-01".to_string(),
                descripcion: "Nómina".to_string(),
            },
        )
        .unwrap();

        // Archivar la subcategoría Café: igual debe aparecer en el informe porque tuvo gasto en el rango
        archivar_categoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaArchivarCategoria { id_categoria: sub.id.clone() },
        )
        .unwrap();

        let informe_cta1 = consultar_gasto_por_categoria(
            &repo,
            &reloj,
            EntradaInformeGastoCategoria {
                fecha_inicio: None,
                fecha_fin: None,
                id_cuenta: Some("cta-1".to_string()),
            },
        )
        .unwrap();
        assert_eq!(informe_cta1.total_general, Some(Decimal::new(2500, 2)));
        assert_eq!(informe_cta1.categorias.len(), 1);
        assert_eq!(informe_cta1.categorias[0].id_categoria, "alimentacion");
        assert_eq!(informe_cta1.categorias[0].subcategorias.len(), 1);
        assert!(informe_cta1.categorias[0].subcategorias[0].archivada);
        assert_eq!(
            informe_cta1.categorias[0].subcategorias[0].total,
            Some(Decimal::new(2500, 2))
        );
    }

    #[test]
    fn expone_campos_grafica_presupuesto_y_desglose_subcategorias() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 20, 12, 0, 0).single().unwrap());
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        let mut ids = IdsSecuenciales { contador: 0 };

        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-1",
            reloj.ahora(),
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-1".to_string(),
                nombre: "Banco".to_string(),
                tipo: TipoCuenta::Banco,
                moneda: CodigoMoneda::USD,
                saldo_inicial: Monto::new(Decimal::new(100000, 2), CodigoMoneda::USD),
            },
        ))
        .unwrap();

        let sub_cafe = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Café".to_string(),
            },
        )
        .unwrap();

        let sub_super = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Supermercado".to_string(),
            },
        )
        .unwrap();

        definir_presupuesto(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaDefinirPresupuesto {
                id_categoria: "alimentacion".to_string(),
                monto_limite: Decimal::new(100, 0),
                umbral_porcentaje: Some(80),
                mes_inicio: Some("2026-12".to_string()),
            },
        )
        .unwrap();

        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "gasto".to_string(),
                monto: "30,00".to_string(),
                categoria: sub_cafe.id.clone(),
                fecha: "2026-12-05".to_string(),
                descripcion: "Latte".to_string(),
            },
        )
        .unwrap();

        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "gasto".to_string(),
                monto: "55,00".to_string(),
                categoria: sub_super.id.clone(),
                fecha: "2026-12-10".to_string(),
                descripcion: "Mercado".to_string(),
            },
        )
        .unwrap();

        let informe = consultar_gasto_por_categoria(
            &repo,
            &reloj,
            EntradaInformeGastoCategoria {
                fecha_inicio: Some("2026-12-01".to_string()),
                fecha_fin: Some("2026-12-31".to_string()),
                id_cuenta: None,
            },
        )
        .unwrap();

        assert_eq!(informe.moneda_base, "USD");
        assert_eq!(informe.total_general, Some(Decimal::new(8500, 2)));
        assert!(informe.tasas_faltantes.is_empty());
        assert_eq!(informe.categorias.len(), 1);

        let cat = &informe.categorias[0];
        assert_eq!(cat.id_categoria, "alimentacion");
        assert_eq!(cat.total, Some(Decimal::new(8500, 2)));
        assert_eq!(cat.presupuesto_limite, Some(Decimal::new(100, 0)));
        assert_eq!(cat.presupuesto_moneda.as_deref(), Some("USD"));
        assert_eq!(cat.umbral_porcentaje, Some(80));
        assert_eq!(cat.porcentaje_consumido, Some(85));
        assert_eq!(cat.estado_presupuesto, Some(EstadoPresupuesto::CercaDelLimite));
        assert_eq!(cat.subcategorias.len(), 2);
        assert_eq!(cat.subcategorias[0].nombre, "Café");
        assert_eq!(cat.subcategorias[0].total, Some(Decimal::new(3000, 2)));
        assert_eq!(cat.subcategorias[1].nombre, "Supermercado");
        assert_eq!(cat.subcategorias[1].total, Some(Decimal::new(5500, 2)));

        // Verifica que el JSON contenga las claves que consume la interfaz (presupuestosService.ts)
        let json = serde_json::to_value(&informe).unwrap();
        let cat_json = &json["categorias"][0];
        assert!(cat_json.get("presupuesto_limite").is_some());
        assert!(cat_json.get("presupuesto_moneda").is_some());
        assert!(cat_json.get("umbral_porcentaje").is_some());
        assert!(cat_json.get("estado_presupuesto").is_some());
        assert!(cat_json.get("porcentaje_consumido").is_some());
        assert!(cat_json.get("subcategorias").is_some());
    }

    #[test]
    fn tasa_faltante_en_una_categoria_no_oculta_el_total_de_otras() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 20, 12, 0, 0).single().unwrap());
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        let mut ids = IdsSecuenciales { contador: 0 };

        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-usd",
            reloj.ahora(),
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-usd".to_string(),
                nombre: "Banco USD".to_string(),
                tipo: TipoCuenta::Banco,
                moneda: CodigoMoneda::USD,
                saldo_inicial: Monto::new(Decimal::new(50000, 2), CodigoMoneda::USD),
            },
        ))
        .unwrap();

        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-eur",
            reloj.ahora(),
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-eur".to_string(),
                nombre: "Banco EUR".to_string(),
                tipo: TipoCuenta::Banco,
                moneda: CodigoMoneda::EUR,
                saldo_inicial: Monto::new(Decimal::new(50000, 2), CodigoMoneda::EUR),
            },
        ))
        .unwrap();

        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "20,00".to_string(),
                categoria: "alimentacion".to_string(),
                fecha: "2026-12-05".to_string(),
                descripcion: "Almuerzo".to_string(),
            },
        )
        .unwrap();

        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-eur".to_string(),
                tipo: "gasto".to_string(),
                monto: "15,00".to_string(),
                categoria: "transporte".to_string(),
                fecha: "2026-12-06".to_string(),
                descripcion: "Tren".to_string(),
            },
        )
        .unwrap();

        let informe = consultar_gasto_por_categoria(
            &repo,
            &reloj,
            EntradaInformeGastoCategoria {
                fecha_inicio: Some("2026-12-01".to_string()),
                fecha_fin: Some("2026-12-31".to_string()),
                id_cuenta: None,
            },
        )
        .unwrap();

        assert_eq!(informe.total_general, None);
        assert_eq!(informe.tasas_faltantes.len(), 1);
        assert_eq!(informe.tasas_faltantes[0].moneda_origen, "EUR");
        assert_eq!(informe.tasas_faltantes[0].moneda_destino, "USD");

        let alim = informe
            .categorias
            .iter()
            .find(|c| c.id_categoria == "alimentacion")
            .unwrap();
        assert_eq!(alim.total, Some(Decimal::new(2000, 2)));
        assert!(alim.tasas_faltantes.is_empty());

        let transp = informe
            .categorias
            .iter()
            .find(|c| c.id_categoria == "transporte")
            .unwrap();
        assert_eq!(transp.total, None);
        assert_eq!(transp.tasas_faltantes.len(), 1);
    }
}
