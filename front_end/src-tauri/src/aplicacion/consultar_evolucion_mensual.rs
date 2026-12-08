use crate::aplicacion::consultar_gasto_por_categoria::parsear_fecha_rango;
use crate::aplicacion::proyeccion_gastos::{
    construir_contexto_conversion, proyectar_gastos_efectivos, sumar_gastos_en_moneda_base,
    GastoProyectado, TasaFaltanteDto,
};
use crate::aplicacion::puertos::{ErrorRepositorio, Reloj, RepositorioLibro};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::EventoLibro;
use crate::dominio::movimiento::TipoMovimiento;
use chrono::{Datelike, Duration, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaEvolucionMensual {
    pub fecha_inicio: Option<String>, // "YYYY-MM-DD"
    pub fecha_fin: Option<String>,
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
    pub meses: Vec<MesEvolucionDto>,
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

// Calcula un rango de los ultimos 12 meses a partir de hoy
fn rango_defecto_12_meses(hoy: NaiveDate) -> (NaiveDate, NaiveDate) {
    let mes_despues_fin = if hoy.month() == 12 {
        NaiveDate::from_ymd_opt(hoy.year() + 1, 1, 1).unwrap_or(hoy)
    } else {
        NaiveDate::from_ymd_opt(hoy.year(), hoy.month() + 1, 1).unwrap_or(hoy)
    };

    let fin = mes_despues_fin - Duration::days(1);

    let contador = hoy.year() * 12 + (hoy.month() as i32 - 1); // Convierte todo en base a meses
    let contador2 = contador - 11; // Le resta 11 meses
    let año = contador2 / 12; // Divide entre 12 para encotrar en que año queda
    let mes = contador2 % 12 + 1; // Ve el resto para poder ver en cual mes queda
    let inicio = NaiveDate::from_ymd_opt(año, mes as u32, 1).unwrap_or(hoy);

    (inicio, fin)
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

fn meses_del_rango(inicio: NaiveDate, fin: NaiveDate) -> Vec<(i32, u32)> {
    let mut actual = inicio.year() * 12 + (inicio.month() as i32 - 1);
    let ultimo = fin.year() * 12 + (fin.month() as i32 - 1);
    let mut meses = Vec::new();
    while actual <= ultimo {
        meses.push((actual / 12, (actual % 12) as u32 + 1));
        actual += 1;
    }
    meses
}

pub fn consultar_evolucion_mensual(
    repo: &dyn RepositorioLibro,
    reloj: &dyn Reloj,
    entrada: EntradaEvolucionMensual,
) -> Result<InformeEvolucionMensualDto, ErrorEvolucionMensual> {
    let hoy = reloj.ahora().date_naive();
    let (inicio_defecto, fin_defecto) = rango_defecto_12_meses(hoy);

    let fecha_inicio = match entrada
        .fecha_inicio
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(f) => parsear_fecha_rango(f, "fecha_inicio")?,
        None => inicio_defecto,
    };
    let fecha_fin = match entrada
        .fecha_fin
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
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
        meses: resultado_meses,
    })
}
