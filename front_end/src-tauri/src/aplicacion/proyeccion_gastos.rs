use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::aplicacion::proyeccion_monedas::{
    catalogo_desde_eventos, moneda_base_desde_eventos, tasas_activas_desde_eventos,
};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::EventoLibro;
use crate::dominio::moneda::{CatalogoMonedas, CodigoMoneda};
use crate::dominio::monto::Monto;
use crate::dominio::movimiento::TipoMovimiento;
use crate::dominio::tasa_cambio::{HistorialTasas, TasaAplicable};

#[derive(Debug, Clone)]
pub(crate) struct GastoProyectado {
    pub id_cuenta: String,
    pub id_categoria: String,
    pub monto: Monto,
    pub fecha: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasaFaltanteDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub fecha: NaiveDate,
    pub mensaje: String,
}

pub(crate) fn proyectar_gastos_efectivos(eventos: &[EventoLibro]) -> Vec<GastoProyectado> {
    let mut por_id: HashMap<String, GastoProyectado> = HashMap::new();
    let mut orden_ids: Vec<String> = Vec::new();
    let mut ids_eventos_vistos = HashSet::new();

    for evento in EventoLibro::ordenar_determinista(eventos) {
        if !ids_eventos_vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::MovimientoRegistrado { datos, .. } => {
                if datos.tipo == TipoMovimiento::Gasto {
                    let id_categoria = datos
                        .categoria
                        .as_ref()
                        .map(|c| c.id.clone())
                        .unwrap_or_else(|| "otros_gastos".to_string());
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
            EventoLibro::GastoDeGrupoAplicado { datos, .. } => {
                orden_ids.push(datos.id_movimiento.clone());
                por_id.insert(
                    datos.id_movimiento.clone(),
                    GastoProyectado {
                        id_cuenta: datos.id_cuenta.clone(),
                        id_categoria: "otros_gastos".to_string(),
                        monto: datos.monto,
                        fecha: datos.fecha.date_naive(),
                    },
                );
            }
            _ => {}
        }
    }

    orden_ids
        .into_iter()
        .filter_map(|id| por_id.remove(&id))
        .collect()
}

pub(crate) struct ContextoConversionMonedaBase {
    pub catalogo: CatalogoMonedas,
    pub moneda_base: CodigoMoneda,
    pub decimales_base: u32,
    pub historial_tasas: HistorialTasas,
}

pub(crate) fn construir_contexto_conversion(
    eventos: &[EventoLibro],
) -> Result<ContextoConversionMonedaBase, ErrorDominio> {
    let catalogo = catalogo_desde_eventos(eventos)?;
    let moneda_base = moneda_base_desde_eventos(eventos);
    let decimales_base = catalogo.decimales(&moneda_base)?;
    let tasas = tasas_activas_desde_eventos(eventos)?;
    let mut historial_tasas = HistorialTasas::nuevo();
    for t in tasas {
        historial_tasas.registrar(t.tasa);
    }
    Ok(ContextoConversionMonedaBase {
        catalogo,
        moneda_base,
        decimales_base,
        historial_tasas,
    })
}

fn convertir_a_moneda(
    monto: &Monto,
    moneda_destino: CodigoMoneda,
    decimales_destino: u32,
    fecha: NaiveDate,
    contexto: &ContextoConversionMonedaBase,
) -> Result<Decimal, ErrorDominio> {
    if monto.moneda == moneda_destino {
        return Ok(monto.cantidad);
    }

    match contexto
        .historial_tasas
        .obtener_tasa_vigente(monto.moneda, moneda_destino, fecha)
    {
        Some(TasaAplicable::Directa(tasa)) => {
            Ok((monto.cantidad * tasa.valor).round_dp(decimales_destino))
        }
        Some(TasaAplicable::Inversa(tasa)) => {
            let div = monto.cantidad.checked_div(tasa.valor).ok_or_else(|| {
                ErrorDominio::tasa_invalida("División por cero al aplicar tasa inversa.")
            })?;
            Ok(div.round_dp(decimales_destino))
        }
        None => Err(ErrorDominio::tasa_no_existente(
            monto.moneda.as_str(),
            moneda_destino.as_str(),
            fecha,
        )),
    }
}

pub(crate) fn sumar_gastos_en_moneda<'a>(
    gastos: impl Iterator<Item = &'a GastoProyectado>,
    moneda_destino: CodigoMoneda,
    contexto: &ContextoConversionMonedaBase,
) -> (Option<Decimal>, Vec<TasaFaltanteDto>) {
    let decimales_destino = contexto
        .catalogo
        .decimales(&moneda_destino)
        .unwrap_or(contexto.decimales_base);
    let mut total = Decimal::ZERO;
    let mut tasas_faltantes: Vec<TasaFaltanteDto> = Vec::new();
    let mut vistas: HashSet<(String, String, NaiveDate)> = HashSet::new();

    for gasto in gastos {
        match convertir_a_moneda(
            &gasto.monto,
            moneda_destino,
            decimales_destino,
            gasto.fecha,
            contexto,
        ) {
            Ok(cantidad_convertida) => {
                total += cantidad_convertida;
            }
            Err(err) => {
                let clave = (
                    gasto.monto.moneda.as_str().to_string(),
                    moneda_destino.as_str().to_string(),
                    gasto.fecha,
                );
                if vistas.insert(clave.clone()) {
                    tasas_faltantes.push(TasaFaltanteDto {
                        moneda_origen: clave.0,
                        moneda_destino: clave.1,
                        fecha: clave.2,
                        mensaje: err.mensaje,
                    });
                }
            }
        }
    }

    if tasas_faltantes.is_empty() {
        (Some(total), tasas_faltantes)
    } else {
        (None, tasas_faltantes)
    }
}

pub(crate) fn sumar_gastos_en_moneda_base<'a>(
    gastos: impl Iterator<Item = &'a GastoProyectado>,
    contexto: &ContextoConversionMonedaBase,
) -> (Option<Decimal>, Vec<TasaFaltanteDto>) {
    sumar_gastos_en_moneda(gastos, contexto.moneda_base, contexto)
}
