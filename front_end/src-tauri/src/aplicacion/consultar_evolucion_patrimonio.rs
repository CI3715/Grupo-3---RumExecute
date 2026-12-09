use std::collections::BTreeMap;
use std::str::FromStr;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::aplicacion::consultar_patrimonio::{
    calcular_patrimonio_en_fecha, preparar_contexto_calculo_patrimonio, ContextoCalculoPatrimonio,
};
use crate::aplicacion::dto::PatrimonioDto;
use crate::aplicacion::puertos::{ErrorRepositorio, Reloj, RepositorioLibro};
use crate::aplicacion::rango_mensual::{meses_del_rango, resolver_rango_mensual, ultimo_dia_mes};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::EventoLibro;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct EntradaEvolucionPatrimonio {
    pub mes_inicio: Option<String>,
    pub mes_fin: Option<String>,
    pub id_cuenta: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TasaFaltantePatrimonioDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub fecha: NaiveDate,
    pub mensaje: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CuentaComposicionPatrimonioDto {
    pub id: String,
    pub nombre: String,
    pub moneda_original: String,
    pub saldo_original: Decimal,
    pub valor_base: Option<Decimal>,
    pub tasas_faltantes: Vec<TasaFaltantePatrimonioDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonedaComposicionPatrimonioDto {
    pub moneda: String,
    pub valor_base: Option<Decimal>,
    pub tasas_faltantes: Vec<TasaFaltantePatrimonioDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PuntoEvolucionPatrimonioDto {
    pub mes: String,
    pub fecha_cierre: NaiveDate,
    pub total: Option<Decimal>,
    pub moneda_base: String,
    pub tasas_faltantes: Vec<TasaFaltantePatrimonioDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InformeEvolucionPatrimonioDto {
    pub fecha_inicio: NaiveDate,
    pub fecha_fin: NaiveDate,
    pub fecha_composicion: NaiveDate,
    pub moneda_base: String,
    pub composicion_por_cuenta: Vec<CuentaComposicionPatrimonioDto>,
    pub composicion_por_moneda: Vec<MonedaComposicionPatrimonioDto>,
    pub puntos: Vec<PuntoEvolucionPatrimonioDto>,
}

#[derive(Debug)]
pub enum ErrorEvolucionPatrimonio {
    Validacion(ErrorDominio),
    Repositorio(ErrorRepositorio),
}

impl From<ErrorDominio> for ErrorEvolucionPatrimonio {
    fn from(error: ErrorDominio) -> Self {
        Self::Validacion(error)
    }
}

impl From<ErrorRepositorio> for ErrorEvolucionPatrimonio {
    fn from(error: ErrorRepositorio) -> Self {
        Self::Repositorio(error)
    }
}

#[derive(Default)]
struct AcumuladoMoneda {
    valor_base: Decimal,
    tasa_faltante: bool,
    tasas_faltantes: Vec<TasaFaltantePatrimonioDto>,
}

pub fn consultar_evolucion_patrimonio(
    repo: &dyn RepositorioLibro,
    reloj: &dyn Reloj,
    entrada: EntradaEvolucionPatrimonio,
) -> Result<InformeEvolucionPatrimonioDto, ErrorEvolucionPatrimonio> {
    let hoy = reloj.ahora().date_naive();
    let (fecha_inicio, fecha_fin) = resolver_rango_mensual(
        entrada.mes_inicio.as_deref(),
        entrada.mes_fin.as_deref(),
        hoy,
    )?;
    let id_cuenta = entrada
        .id_cuenta
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty());

    let eventos = repo.listar_eventos()?;
    let eventos_ordenados = EventoLibro::ordenar_determinista(&eventos);
    let contexto = preparar_contexto_calculo_patrimonio(&eventos)?;

    let composicion_actual =
        calcular_patrimonio_en_fecha(&eventos_ordenados, hoy, id_cuenta, &contexto)?;
    let (composicion_por_cuenta, composicion_por_moneda) =
        calcular_composicion(&composicion_actual, hoy, &contexto)?;

    let mut puntos = Vec::new();
    for (anio, mes) in meses_del_rango(fecha_inicio, fecha_fin) {
        let primer_dia = NaiveDate::from_ymd_opt(anio, mes, 1)
            .ok_or_else(|| ErrorDominio::new("mes", "El mes del informe no es válido."))?;
        let fecha_cierre = ultimo_dia_mes(primer_dia).min(fecha_fin);
        let patrimonio =
            calcular_patrimonio_en_fecha(&eventos_ordenados, fecha_cierre, id_cuenta, &contexto)?;
        let tasas_faltantes = listar_tasas_faltantes(&patrimonio, fecha_cierre)?;
        let total = if tasas_faltantes.is_empty() {
            patrimonio
                .total_consolidado
                .as_deref()
                .map(parsear_decimal)
                .transpose()?
        } else {
            None
        };

        puntos.push(PuntoEvolucionPatrimonioDto {
            mes: format!("{anio:04}-{mes:02}"),
            fecha_cierre,
            total,
            moneda_base: contexto.moneda_base.codigo.clone(),
            tasas_faltantes,
        });
    }

    Ok(InformeEvolucionPatrimonioDto {
        fecha_inicio,
        fecha_fin,
        fecha_composicion: hoy,
        moneda_base: contexto.moneda_base.codigo.clone(),
        composicion_por_cuenta,
        composicion_por_moneda,
        puntos,
    })
}

fn calcular_composicion(
    patrimonio: &PatrimonioDto,
    fecha: NaiveDate,
    contexto: &ContextoCalculoPatrimonio,
) -> Result<
    (
        Vec<CuentaComposicionPatrimonioDto>,
        Vec<MonedaComposicionPatrimonioDto>,
    ),
    ErrorDominio,
> {
    let mut cuentas = Vec::with_capacity(patrimonio.cuentas.len());
    let mut por_moneda: BTreeMap<String, AcumuladoMoneda> = BTreeMap::new();

    for cuenta in &patrimonio.cuentas {
        let saldo_original = parsear_decimal(&cuenta.saldo_original)?;
        let valor_base = cuenta
            .saldo_convertido
            .as_deref()
            .map(parsear_decimal)
            .transpose()?;
        let faltantes = if valor_base.is_none() && saldo_original != Decimal::ZERO {
            vec![crear_tasa_faltante(
                &cuenta.moneda_original,
                &contexto.moneda_base.codigo,
                fecha,
            )]
        } else {
            Vec::new()
        };

        let acumulado = por_moneda
            .entry(cuenta.moneda_original.clone())
            .or_default();
        if let Some(valor) = valor_base {
            acumulado.valor_base = acumulado.valor_base.checked_add(valor).ok_or_else(|| {
                ErrorDominio::new(
                    "composicion_por_moneda",
                    "La composición por moneda excede la precisión decimal permitida.",
                )
            })?;
        } else if saldo_original != Decimal::ZERO {
            acumulado.tasa_faltante = true;
            agregar_tasas_faltantes(&mut acumulado.tasas_faltantes, &faltantes);
        }

        cuentas.push(CuentaComposicionPatrimonioDto {
            id: cuenta.id.clone(),
            nombre: cuenta.nombre.clone(),
            moneda_original: cuenta.moneda_original.clone(),
            saldo_original,
            valor_base,
            tasas_faltantes: faltantes,
        });
    }

    let monedas = por_moneda
        .into_iter()
        .map(|(moneda, acumulado)| MonedaComposicionPatrimonioDto {
            moneda,
            valor_base: if acumulado.tasa_faltante {
                None
            } else {
                Some(
                    acumulado
                        .valor_base
                        .round_dp(contexto.moneda_base.decimales),
                )
            },
            tasas_faltantes: acumulado.tasas_faltantes,
        })
        .collect();

    Ok((cuentas, monedas))
}

fn listar_tasas_faltantes(
    patrimonio: &PatrimonioDto,
    fecha: NaiveDate,
) -> Result<Vec<TasaFaltantePatrimonioDto>, ErrorDominio> {
    let mut faltantes = Vec::new();
    for cuenta in &patrimonio.cuentas {
        let saldo = parsear_decimal(&cuenta.saldo_original)?;
        if cuenta.saldo_convertido.is_none() && saldo != Decimal::ZERO {
            agregar_tasas_faltantes(
                &mut faltantes,
                &[crear_tasa_faltante(
                    &cuenta.moneda_original,
                    &patrimonio.moneda_base,
                    fecha,
                )],
            );
        }
    }
    Ok(faltantes)
}

fn agregar_tasas_faltantes(
    destino: &mut Vec<TasaFaltantePatrimonioDto>,
    nuevas: &[TasaFaltantePatrimonioDto],
) {
    for nueva in nuevas {
        if !destino.contains(nueva) {
            destino.push(nueva.clone());
        }
    }
}

fn crear_tasa_faltante(
    moneda_origen: &str,
    moneda_destino: &str,
    fecha: NaiveDate,
) -> TasaFaltantePatrimonioDto {
    TasaFaltantePatrimonioDto {
        moneda_origen: moneda_origen.to_string(),
        moneda_destino: moneda_destino.to_string(),
        fecha,
        mensaje: format!(
            "Falta la tasa de cambio {} → {} para el cierre {}.",
            moneda_origen, moneda_destino, fecha
        ),
    }
}

fn parsear_decimal(valor: &str) -> Result<Decimal, ErrorDominio> {
    Decimal::from_str(valor).map_err(|_| {
        ErrorDominio::new(
            "valor",
            "No se pudo interpretar un valor decimal del cálculo de patrimonio.",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, Datelike, TimeZone, Utc};

    use crate::aplicacion::puertos::Reloj;
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::evento::{
        DatosCuentaCreada, DatosMovimientoRegistrado, DatosTasaRegistrada,
    };
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::dominio::movimiento::TipoMovimiento;
    use crate::dominio::tasa_cambio::ParMonedas;
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;

    struct RelojFijo(DateTime<Utc>);

    impl Reloj for RelojFijo {
        fn ahora(&self) -> DateTime<Utc> {
            self.0
        }
    }

    fn fecha(anio: i32, mes: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
    }

    fn instante(anio: i32, mes: u32, dia: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(anio, mes, dia, 12, 0, 0)
            .single()
            .unwrap()
    }

    fn cuenta(id: &str, moneda: CodigoMoneda, saldo: Decimal) -> EventoLibro {
        EventoLibro::nuevo_cuenta_creada(
            format!("evt-{id}"),
            instante(2026, 1, 1),
            "disp-1",
            DatosCuentaCreada {
                id_cuenta: id.to_string(),
                nombre: format!("Cuenta {id}"),
                tipo: TipoCuenta::Banco,
                moneda,
                saldo_inicial: Monto::new(saldo, moneda),
            },
        )
    }

    fn movimiento(id: &str, cuenta: &str, fecha: NaiveDate, monto: Decimal) -> EventoLibro {
        EventoLibro::nuevo_movimiento_registrado(
            format!("evt-{id}"),
            instante(fecha.year(), fecha.month(), fecha.day()),
            "disp-1",
            DatosMovimientoRegistrado {
                id_movimiento: id.to_string(),
                id_cuenta: cuenta.to_string(),
                tipo: TipoMovimiento::Ingreso,
                monto: Monto::new(monto, CodigoMoneda::USD),
                categoria: None,
                fecha,
                descripcion: "Ingreso".to_string(),
            },
        )
    }

    fn tasa(id: &str, fecha: NaiveDate, valor: Decimal) -> EventoLibro {
        EventoLibro::nuevo_tasa_registrada(
            format!("evt-{id}"),
            instante(fecha.year(), fecha.month(), fecha.day()),
            "disp-1",
            DatosTasaRegistrada {
                par_monedas: ParMonedas::nuevo(CodigoMoneda::EUR, CodigoMoneda::USD).unwrap(),
                valor,
                fecha,
                fuente: "Prueba".to_string(),
            },
        )
    }

    #[test]
    fn usa_tasa_vigente_al_cierre_y_filtra_por_cuenta() {
        let reloj = RelojFijo(instante(2026, 3, 8));
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        repo.guardar(cuenta("eur", CodigoMoneda::EUR, Decimal::TEN))
            .unwrap();
        repo.guardar(cuenta("usd", CodigoMoneda::USD, Decimal::new(500, 2)))
            .unwrap();
        repo.guardar(tasa("tasa-enero", fecha(2026, 1, 31), Decimal::new(2, 0)))
            .unwrap();
        repo.guardar(tasa("tasa-febrero", fecha(2026, 2, 28), Decimal::new(3, 0)))
            .unwrap();

        let entrada = serde_json::from_value(serde_json::json!({
            "mes_inicio": "2026-01",
            "mes_fin": "2026-02",
            "id_cuenta": "eur"
        }))
        .unwrap();
        let informe = consultar_evolucion_patrimonio(&repo, &reloj, entrada).unwrap();

        assert_eq!(informe.puntos.len(), 2);
        assert_eq!(informe.puntos[0].total, Some(Decimal::new(20, 0)));
        assert_eq!(informe.puntos[1].total, Some(Decimal::new(30, 0)));
        assert_eq!(
            informe.composicion_por_cuenta[0].valor_base,
            Some(Decimal::new(30, 0))
        );
        assert_eq!(informe.fecha_composicion, fecha(2026, 3, 8));
    }

    #[test]
    fn marca_todas_las_tasas_faltantes_sin_total_parcial() {
        let reloj = RelojFijo(instante(2026, 12, 8));
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        repo.guardar(cuenta("eur", CodigoMoneda::EUR, Decimal::new(2500, 2)))
            .unwrap();
        repo.guardar(cuenta("usd", CodigoMoneda::USD, Decimal::new(300, 2)))
            .unwrap();

        let informe = consultar_evolucion_patrimonio(
            &repo,
            &reloj,
            EntradaEvolucionPatrimonio {
                mes_inicio: Some("2026-12".to_string()),
                mes_fin: Some("2026-12".to_string()),
                id_cuenta: None,
            },
        )
        .unwrap();

        let punto = &informe.puntos[0];
        assert_eq!(punto.fecha_cierre, fecha(2026, 12, 8));
        assert_eq!(punto.total, None);
        assert_eq!(punto.tasas_faltantes.len(), 1);
        assert_eq!(punto.tasas_faltantes[0].moneda_origen, "EUR");
        assert_eq!(punto.tasas_faltantes[0].moneda_destino, "USD");
        assert_eq!(punto.tasas_faltantes[0].fecha, fecha(2026, 12, 8));
        assert_eq!(informe.composicion_por_moneda[0].valor_base, None);
    }

    #[test]
    fn limita_el_mes_en_curso_a_hoy() {
        let hoy = fecha(2026, 12, 8);
        let reloj = RelojFijo(instante(2026, 12, 8));
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        repo.guardar(cuenta("usd", CodigoMoneda::USD, Decimal::new(10000, 2)))
            .unwrap();
        repo.guardar(movimiento("ingreso-hoy", "usd", hoy, Decimal::new(2000, 2)))
            .unwrap();
        repo.guardar(movimiento(
            "ingreso-futuro",
            "usd",
            fecha(2026, 12, 9),
            Decimal::new(9900, 2),
        ))
        .unwrap();

        let informe = consultar_evolucion_patrimonio(
            &repo,
            &reloj,
            EntradaEvolucionPatrimonio {
                mes_inicio: Some("2026-12".to_string()),
                mes_fin: Some("2026-12".to_string()),
                id_cuenta: None,
            },
        )
        .unwrap();

        assert_eq!(informe.puntos[0].fecha_cierre, hoy);
        assert_eq!(informe.puntos[0].total, Some(Decimal::new(120, 0)));
    }
}
