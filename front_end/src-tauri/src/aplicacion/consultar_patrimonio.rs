use crate::aplicacion::dto::ConsultarPatrimonioEntrada;
use crate::aplicacion::proyeccion_monedas::{
    catalogo_desde_eventos, moneda_base_desde_eventos, tasas_activas_desde_eventos,
};
use crate::aplicacion::puertos::{ErrorRepositorio, Reloj, RepositorioLibro};
use crate::dominio::cuenta::Cuenta;
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::EventoLibro;
use crate::dominio::monto::Monto;
use crate::dominio::movimiento::{
    aplicar_movimiento_a_saldo, validar_fecha_no_futura, Movimiento, TipoMovimiento,
};
use rust_decimal::Decimal;
use std::collections::HashSet;
use chrono::NaiveDate;

use crate::aplicacion::dto::{
    CuentaPatrimonioDto, CuentaPatrimonioProyeccion, ErrorValidacionDto, MonedaBaseProyeccion,
    PatrimonioDto, SubtotalPatrimonioDto, TasaCambioProyeccion, TasaFaltanteDto, TasaUsadaDto,
};

#[derive(Debug)]
pub enum ErrorConsultarPatrimonio {
    Validacion(ErrorDominio),
    Repositorio(ErrorRepositorio),
}

impl From<ErrorDominio> for ErrorConsultarPatrimonio {
    fn from(error: ErrorDominio) -> Self {
        Self::Validacion(error)
    }
}

impl From<ErrorRepositorio> for ErrorConsultarPatrimonio {
    fn from(error: ErrorRepositorio) -> Self {
        Self::Repositorio(error)
    }
}

struct CuentaProyectada {
    cuenta: Cuenta,
    saldo: Monto,
}

pub(crate) struct ContextoCalculoPatrimonio {
    pub moneda_base: MonedaBaseProyeccion,
    tasas: Vec<TasaCambioProyeccion>,
}

pub(crate) fn preparar_contexto_calculo_patrimonio(
    eventos: &[EventoLibro],
) -> Result<ContextoCalculoPatrimonio, ErrorDominio> {
    let catalogo = catalogo_desde_eventos(eventos)?;
    let codigo_base = moneda_base_desde_eventos(eventos);
    let decimales_base = catalogo.decimales(&codigo_base)?;
    let tasas = tasas_activas_desde_eventos(eventos)?
        .into_iter()
        .map(|identificada| TasaCambioProyeccion {
            id: identificada.id,
            origen: identificada.tasa.par.origen.to_string(),
            destino: identificada.tasa.par.destino.to_string(),
            valor: identificada.tasa.valor,
            fecha_vigencia: identificada.tasa.fecha.to_string(),
            fuente: identificada.tasa.fuente,
            orden_registro: identificada.orden_registro,
        })
        .collect();

    Ok(ContextoCalculoPatrimonio {
        moneda_base: MonedaBaseProyeccion {
            codigo: codigo_base.to_string(),
            decimales: decimales_base,
        },
        tasas,
    })
}

pub fn consultar_patrimonio(
    repo: &dyn RepositorioLibro,
    reloj: &dyn Reloj,
    entrada: ConsultarPatrimonioEntrada,
) -> Result<PatrimonioDto, ErrorConsultarPatrimonio> {
    let eventos = repo.listar_eventos()?;
    let ahora = reloj.ahora();
    
    let fecha_consulta = match entrada.fecha_consulta {
        Some(fecha) => NaiveDate::parse_from_str(fecha.trim(), "%Y-%m-%d")
            .map_err(|_| {
                ErrorDominio::fecha_invalida(
                    "La fecha de consulta debe tener el formato YYYY-MM-DD y ser válida."
                )
            })?,
        None => ahora.date_naive(),
    };
    validar_fecha_no_futura(fecha_consulta, ahora)?;

    let contexto = preparar_contexto_calculo_patrimonio(&eventos)?;
    let eventos_ordenados = EventoLibro::ordenar_determinista(&eventos);
    calcular_patrimonio_en_fecha(&eventos_ordenados, fecha_consulta, None, &contexto)
        .map_err(ErrorConsultarPatrimonio::Validacion)
}

pub(crate) fn calcular_patrimonio_en_fecha(
    eventos_ordenados: &[&EventoLibro],
    fecha_consulta: NaiveDate,
    id_cuenta: Option<&str>,
    contexto: &ContextoCalculoPatrimonio,
) -> Result<PatrimonioDto, ErrorDominio> {
    let cuentas = reconstruir_cuentas(eventos_ordenados, fecha_consulta)?
        .into_iter()
        .filter(|proyectada| id_cuenta.is_none_or(|id| proyectada.cuenta.id == id))
        .map(|proyectada| CuentaPatrimonioProyeccion {
            id: proyectada.cuenta.id,
            nombre: proyectada.cuenta.nombre,
            tipo: proyectada.cuenta.tipo.as_str().to_string(),
            saldo: proyectada.saldo.cantidad,
            moneda: proyectada.saldo.moneda.to_string(),
        })
        .collect::<Vec<_>>();

    calcular_patrimonio(
        &fecha_consulta.to_string(),
        &contexto.moneda_base,
        &cuentas,
        &contexto.tasas,
    )
    .map_err(|error| ErrorDominio::new(error.campo, error.mensaje))
}

fn reconstruir_cuentas(
    eventos_ordenados: &[&EventoLibro],
    fecha_consulta: NaiveDate,
) -> Result<Vec<CuentaProyectada>, ErrorDominio> {
    let mut cuentas: Vec<CuentaProyectada> = Vec::new();
    let mut cuentas_futuras = HashSet::new();
    let mut eventos_vistos = HashSet::new();

    // Primera pasada: identificar las cuentas existentes
    // a la fecha de consulta y las que se crearon después.
    for evento in eventos_ordenados {
        if !eventos_vistos.insert(evento.id().to_string()) {
            continue;
        }

        if let EventoLibro::CuentaCreada {
            datos,
            momento_registro,
            ..
        } = evento
        {
            let fecha_creacion = momento_registro
                .with_timezone(&chrono::Local)
                .date_naive();

            if fecha_creacion <= fecha_consulta {
                cuentas.push(CuentaProyectada {
                    cuenta: Cuenta {
                        id: datos.id_cuenta.clone(),
                        nombre: datos.nombre.clone(),
                        tipo: datos.tipo,
                        moneda: datos.moneda,
                        saldo_inicial: datos.saldo_inicial,
                    },
                    saldo: datos.saldo_inicial,
                });
            } else {
                cuentas_futuras.insert(datos.id_cuenta.clone());
            }
        }
    }

    // Segunda pasada: aplicar los movimientos históricos.
    // Las cuentas ya fueron reconstruidas independientemente
    // del orden de llegada de los eventos.
    eventos_vistos.clear();

    for evento in eventos_ordenados {
        if !eventos_vistos.insert(evento.id().to_string()) {
            continue;
        }

        let movimiento = match evento {
            EventoLibro::MovimientoRegistrado { datos, .. }
                if datos.fecha <= fecha_consulta =>
            {
                Some(Movimiento {
                    id: datos.id_movimiento.clone(),
                    id_cuenta: datos.id_cuenta.clone(),
                    tipo: datos.tipo,
                    monto: datos.monto,
                    categoria: datos.categoria.clone(),
                    fecha: datos.fecha,
                    descripcion: datos.descripcion.clone(),
                    id_movimiento_referenciado: None,
                    es_gasto_grupo: false,
                })
            }

            EventoLibro::MovimientoCorregido { datos, .. }
                if datos.fecha <= fecha_consulta =>
            {
                Some(Movimiento {
                    id: datos.id_ajuste.clone(),
                    id_cuenta: datos.id_cuenta.clone(),
                    tipo: TipoMovimiento::Ajuste,
                    monto: datos.monto_ajuste,
                    categoria: None,
                    fecha: datos.fecha,
                    descripcion: datos.descripcion.clone(),
                    id_movimiento_referenciado: Some(
                        datos.id_movimiento_original.clone()
                    ),
                    es_gasto_grupo: false,
                })
            }

            EventoLibro::GastoDeGrupoAplicado { datos, .. }
                if datos.fecha.date_naive() <= fecha_consulta =>
            {
                Some(Movimiento {
                    id: datos.id_movimiento.clone(),
                    id_cuenta: datos.id_cuenta.clone(),
                    tipo: TipoMovimiento::Gasto,
                    monto: datos.monto,
                    categoria: None,
                    fecha: datos.fecha.date_naive(),
                    descripcion: format!(
                        "{} · {}",
                        datos.nombre_grupo,
                        datos.concepto
                    ),
                    id_movimiento_referenciado: None,
                    es_gasto_grupo: true,
                })
            }

            _ => None,
        };

        if let Some(movimiento) = movimiento {
            let cuenta_existe = cuentas
                .iter()
                .any(|c| c.cuenta.id == movimiento.id_cuenta);

            // Si la cuenta fue creada después de la fecha
            // consultada, todavía no debe aparecer en el
            // patrimonio de ese momento.
            if !cuenta_existe
                && cuentas_futuras.contains(&movimiento.id_cuenta)
            {
                continue;
            }

            // Una referencia a una cuenta realmente
            // inexistente sigue produciendo un error.
            aplicar_a_cuenta(&mut cuentas, &movimiento)?;
        }
    }

    Ok(cuentas)
}

fn aplicar_a_cuenta(
    cuentas: &mut [CuentaProyectada],
    movimiento: &Movimiento,
) -> Result<(), ErrorDominio> {
    let cuenta = cuentas
        .iter_mut()
        .find(|cuenta| cuenta.cuenta.id == movimiento.id_cuenta)
        .ok_or_else(|| {
            ErrorDominio::new(
                "id_cuenta",
                format!(
                    "El movimiento '{}' referencia una cuenta inexistente.",
                    movimiento.id
                ),
            )
        })?;
    cuenta.saldo = aplicar_movimiento_a_saldo(&cuenta.saldo, movimiento)?;
    Ok(())
}

//fn fecha_del_dia(fecha: &str) -> &str {
//    fecha.get(..10).unwrap_or(fecha)
//}

#[derive(Debug, Clone, Copy)]
struct TasaSeleccionada<'a> {
    tasa: &'a TasaCambioProyeccion,
    inversa: bool,
}

pub fn calcular_patrimonio(
    fecha_consulta: &str,
    moneda_base: &MonedaBaseProyeccion,
    cuentas: &[CuentaPatrimonioProyeccion],
    tasas: &[TasaCambioProyeccion],
) -> Result<PatrimonioDto, ErrorValidacionDto> {
    validar_fecha(fecha_consulta, "fecha_consulta")?;
    validar_codigo_moneda(&moneda_base.codigo, "moneda_base")?;
    if moneda_base.decimales > 8 {
        return Err(error_validacion(
            "moneda_base",
            "La moneda base no puede admitir más de 8 decimales.",
        ));
    }

    let mut subtotales: Vec<(String, Decimal)> = Vec::new();
    for cuenta in cuentas {
        validar_codigo_moneda(&cuenta.moneda, "moneda_original")?;
        if let Some((_, total)) = subtotales
            .iter_mut()
            .find(|(moneda, _)| moneda == &cuenta.moneda)
        {
            *total = total.checked_add(cuenta.saldo).ok_or_else(|| {
                error_validacion(
                    "saldo",
                    "El subtotal excede la precisión decimal permitida.",
                )
            })?;
        } else {
            subtotales.push((cuenta.moneda.clone(), cuenta.saldo));
        }
    }

    for tasa in tasas {
        validar_codigo_moneda(&tasa.origen, "origen")?;
        validar_codigo_moneda(&tasa.destino, "destino")?;
        validar_fecha(&tasa.fecha_vigencia, "fecha_vigencia")?;
        if tasa.origen == tasa.destino {
            return Err(error_validacion(
                "par_moneda",
                "El origen y el destino de una tasa deben ser distintos.",
            ));
        }
        if tasa.valor <= Decimal::ZERO {
            return Err(error_validacion(
                "valor",
                "El valor de la tasa debe ser mayor que cero.",
            ));
        }
        if tasa.fuente.trim().is_empty() {
            return Err(error_validacion(
                "fuente",
                "La fuente de la tasa no puede estar vacía.",
            ));
        }
    }

    let mut cuentas_dto = Vec::with_capacity(cuentas.len());
    let mut tasas_usadas: Vec<TasaUsadaDto> = Vec::new();
    let mut total = Decimal::ZERO;
    let mut tasa_faltante = None;

    for cuenta in cuentas {
        let seleccion =
            seleccionar_tasa(&cuenta.moneda, &moneda_base.codigo, fecha_consulta, tasas);

        if cuenta.moneda == moneda_base.codigo {
            total = total.checked_add(cuenta.saldo).ok_or_else(|| {
                error_validacion(
                    "total_consolidado",
                    "El total consolidado excede la precisión decimal permitida.",
                )
            })?;
            cuentas_dto.push(CuentaPatrimonioDto {
                id: cuenta.id.clone(),
                nombre: cuenta.nombre.clone(),
                tipo: cuenta.tipo.clone(),
                saldo_original: cuenta.saldo.to_string(),
                moneda_original: cuenta.moneda.clone(),
                tasa_aplicada: Some("1".to_string()),
                saldo_convertido: Some(cuenta.saldo.to_string()),
                saldo_convertido_formateado: Some(formatear_decimal(
                    cuenta.saldo.round_dp(moneda_base.decimales),
                    moneda_base.decimales,
                ))
            });
            continue;
        }

        if let Some(seleccion) = seleccion {
            let factor = if seleccion.inversa {
                Decimal::ONE
                    .checked_div(seleccion.tasa.valor)
                    .ok_or_else(|| {
                        error_validacion(
                            "valor",
                            "No se pudo calcular la tasa inversa con precisión decimal.",
                        )
                    })?
            } else {
                seleccion.tasa.valor
            };
            let convertido = cuenta.saldo.checked_mul(factor).ok_or_else(|| {
                error_validacion(
                    "saldo_convertido",
                    "La conversión excede la precisión decimal permitida.",
                )
            })?;
            total = total.checked_add(convertido).ok_or_else(|| {
                error_validacion(
                    "total_consolidado",
                    "El total consolidado excede la precisión decimal permitida.",
                )
            })?;

            if !tasas_usadas.iter().any(|usada| {
                usada.moneda_origen == seleccion.tasa.origen
                    && usada.moneda_destino == seleccion.tasa.destino
                    && usada.fecha_vigencia == seleccion.tasa.fecha_vigencia
                    && usada.valor_registrado == seleccion.tasa.valor.normalize().to_string()
                    && usada.inversa == seleccion.inversa
            }) {
                tasas_usadas.push(TasaUsadaDto {
                    moneda_origen: seleccion.tasa.origen.clone(),
                    moneda_destino: seleccion.tasa.destino.clone(),
                    valor: factor.normalize().to_string(),
                    valor_registrado: seleccion.tasa.valor.normalize().to_string(),
                    fecha_vigencia: seleccion.tasa.fecha_vigencia.clone(),
                    fuente: seleccion.tasa.fuente.clone(),
                    inversa: seleccion.inversa,
                });
            }

            cuentas_dto.push(CuentaPatrimonioDto {
                id: cuenta.id.clone(),
                nombre: cuenta.nombre.clone(),
                tipo: cuenta.tipo.clone(),
                saldo_original: cuenta.saldo.to_string(),
                moneda_original: cuenta.moneda.clone(),
                tasa_aplicada: Some(factor.normalize().to_string()),
                saldo_convertido: Some(convertido.to_string()),
                saldo_convertido_formateado: Some(formatear_decimal(
                    convertido.round_dp(moneda_base.decimales),
                    moneda_base.decimales,
                ))
            });
        } else {
            if cuenta.saldo != Decimal::ZERO && tasa_faltante.is_none() {
                tasa_faltante = Some(TasaFaltanteDto {
                    moneda_origen: cuenta.moneda.clone(),
                    moneda_destino: moneda_base.codigo.clone(),
                    fecha_requerida: fecha_consulta.to_string(),
                    mensaje: format!(
                        "No se puede calcular el patrimonio consolidado al {fecha_consulta} porque falta la tasa de cambio para el par {} -> {}.",
                        cuenta.moneda, moneda_base.codigo
                    ),
                });
            }

            cuentas_dto.push(CuentaPatrimonioDto {
                id: cuenta.id.clone(),
                nombre: cuenta.nombre.clone(),
                tipo: cuenta.tipo.clone(),
                saldo_original: cuenta.saldo.to_string(),
                moneda_original: cuenta.moneda.clone(),
                tasa_aplicada: None,
                saldo_convertido: if cuenta.saldo == Decimal::ZERO {
                    Some("0".to_string())
                } else {
                    None
                },
                saldo_convertido_formateado: if cuenta.saldo == Decimal::ZERO {
                    Some(formatear_decimal(
                        Decimal::ZERO,
                        moneda_base.decimales,
                    ))
                } else {
                    None
                },
            });
        }
    }

    let subtotales = subtotales
        .into_iter()
        .map(|(moneda, total)| {
            let mut convertido = Some(Decimal::ZERO);
        
            for cuenta in cuentas_dto
                .iter()
                .filter(|c| c.moneda_original == moneda)
            {
                let Some(valor) = &cuenta.saldo_convertido else {
                    convertido = None;
                    break;
                };
            
                let monto = Decimal::from_str_exact(valor).map_err(|_| {
                    error_validacion(
                        "saldo_convertido",
                        "No se pudo interpretar el saldo convertido.",
                    )
                })?;
            
                let acumulado = convertido.unwrap();
            
                convertido = Some(
                    acumulado.checked_add(monto).ok_or_else(|| {
                        error_validacion(
                            "subtotal_convertido",
                            "El subtotal excede la precisión decimal permitida.",
                        )
                    })?,
                );
            }
        
            Ok(SubtotalPatrimonioDto {
                moneda,
                total: total.to_string(),
                subtotal_convertido_formateado: convertido.map(|valor| {
                    formatear_decimal(
                        valor.round_dp(moneda_base.decimales),
                        moneda_base.decimales,
                    )
                }),
            })
        })
        .collect::<Result<Vec<_>, ErrorValidacionDto>>()?;

    let total_consolidado = if tasa_faltante.is_none() {
        Some(formatear_decimal(
            total.round_dp(moneda_base.decimales),
            moneda_base.decimales,
        ))
    } else {
        None
    };

    Ok(PatrimonioDto {
        fecha_consulta: fecha_consulta.to_string(),
        moneda_base: moneda_base.codigo.clone(),
        decimales_base: moneda_base.decimales,
        cuentas: cuentas_dto,
        subtotales,
        tasas_usadas,
        total_consolidado,
        tasa_faltante,
    })
}

fn seleccionar_tasa<'a>(
    origen: &str,
    destino: &str,
    fecha_consulta: &str,
    tasas: &'a [TasaCambioProyeccion],
) -> Option<TasaSeleccionada<'a>> {
    if let Some(tasa) = tasa_vigente(tasas, origen, destino, fecha_consulta) {
        return Some(TasaSeleccionada {
            tasa,
            inversa: false,
        });
    }

    tasa_vigente(tasas, destino, origen, fecha_consulta).map(|tasa| TasaSeleccionada {
        tasa,
        inversa: true,
    })
}

fn tasa_vigente<'a>(
    tasas: &'a [TasaCambioProyeccion],
    origen: &str,
    destino: &str,
    fecha_consulta: &str,
) -> Option<&'a TasaCambioProyeccion> {
    tasas
        .iter()
        .filter(|tasa| {
            tasa.origen == origen
                && tasa.destino == destino
                && tasa.fecha_vigencia.as_str() <= fecha_consulta
        })
        .max_by(|izquierda, derecha| {
            izquierda
                .fecha_vigencia
                .cmp(&derecha.fecha_vigencia)
                .then_with(|| izquierda.orden_registro.cmp(&derecha.orden_registro))
        })
}

fn validar_codigo_moneda(codigo: &str, campo: &str) -> Result<(), ErrorValidacionDto> {
    let valido = (3..=5).contains(&codigo.len())
        && codigo.bytes().all(|caracter| caracter.is_ascii_uppercase());
    if valido {
        Ok(())
    } else {
        Err(error_validacion(
            campo,
            "El código de moneda debe tener de 3 a 5 letras mayúsculas ASCII.",
        ))
    }
}

fn validar_fecha(fecha: &str, campo: &str) -> Result<(), ErrorValidacionDto> {
    NaiveDate::parse_from_str(fecha, "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| {
            error_validacion(
                campo,
                "La fecha debe tener el formato YYYY-MM-DD y ser válida.",
            )
        })
}

//fn es_bisiesto(anio: u32) -> bool {
//    anio.is_multiple_of(400) || (anio.is_multiple_of(4) && !anio.is_multiple_of(100))
//}

fn formatear_decimal(valor: Decimal, decimales: u32) -> String {
    let texto = valor.to_string();
    let (entero, fraccion) = texto.split_once('.').unwrap_or((&texto, ""));
    if decimales == 0 {
        return entero.to_string();
    }
    let fraccion = &fraccion[..fraccion.len().min(decimales as usize)];
    format!(
        "{entero}.{fraccion}{}",
        "0".repeat(decimales as usize - fraccion.len())
    )
}

fn error_validacion(campo: &str, mensaje: &str) -> ErrorValidacionDto {
    ErrorValidacionDto {
        campo: campo.to_string(),
        mensaje: mensaje.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeZone, Utc};

    use super::*;
    use crate::aplicacion::puertos::Reloj;
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::evento::{
        DatosCuentaCreada, DatosMovimientoCorregido, DatosMovimientoRegistrado,
    };
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::dominio::movimiento::TipoMovimiento;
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

    fn instante(
        anio: i32,
        mes: u32,
        dia: u32,
        hora: u32,
        minuto: u32,
        segundo: u32,
    ) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(anio, mes, dia, hora, minuto, segundo)
            .single()
            .unwrap()
    }

    #[test]
    fn saldos_convergen_sin_importar_el_orden_de_llegada_de_eventos() {
        let reloj = RelojFijo(
            Utc.with_ymd_and_hms(2026, 10, 20, 12, 0, 0)
                .single()
                .unwrap(),
        );

        let ev_cuenta = EventoLibro::nuevo_cuenta_creada(
            "evt-1",
            instante(2026, 10, 10, 8, 0, 0),
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-1".into(),
                nombre: "Principal".into(),
                tipo: TipoCuenta::Banco,
                moneda: CodigoMoneda::USD,
                saldo_inicial: Monto::new(Decimal::new(100000, 2), CodigoMoneda::USD),
            },
        );
        let ev_ingreso = EventoLibro::nuevo_movimiento_registrado(
            "evt-2",
            instante(2026, 10, 11, 9, 0, 0),
            "disp-b",
            DatosMovimientoRegistrado {
                id_movimiento: "mov-1".into(),
                id_cuenta: "cta-1".into(),
                tipo: TipoMovimiento::Ingreso,
                monto: Monto::new(Decimal::new(50000, 2), CodigoMoneda::USD),
                categoria: None,
                fecha: fecha(2026, 10, 11),
                descripcion: "Ingreso".into(),
            },
        );
        let ev_ajuste = EventoLibro::nuevo_movimiento_corregido(
            "evt-3",
            instante(2026, 10, 12, 10, 0, 0),
            "disp-a",
            DatosMovimientoCorregido {
                id_ajuste: "aju-1".into(),
                id_movimiento_original: "mov-1".into(),
                id_cuenta: "cta-1".into(),
                monto_original: Monto::new(Decimal::new(50000, 2), CodigoMoneda::USD),
                monto_nuevo: Monto::new(Decimal::new(35000, 2), CodigoMoneda::USD),
                monto_ajuste: Monto::new(Decimal::new(-15000, 2), CodigoMoneda::USD),
                fecha: fecha(2026, 10, 12),
                descripcion: "Corrección".into(),
            },
        );

        let mut repo_directo = RepositorioLibroEnMemoria::nuevo();
        repo_directo.guardar(ev_cuenta.clone()).unwrap();
        repo_directo.guardar(ev_ingreso.clone()).unwrap();
        repo_directo.guardar(ev_ajuste.clone()).unwrap();

        let mut repo_inverso = RepositorioLibroEnMemoria::nuevo();
        repo_inverso.guardar(ev_ajuste).unwrap();
        repo_inverso.guardar(ev_ingreso).unwrap();
        repo_inverso.guardar(ev_cuenta).unwrap();

        let pat_directo = consultar_patrimonio(
            &repo_directo,
            &reloj,
            ConsultarPatrimonioEntrada {
                fecha_consulta: Some("2026-10-20".into()),
            },
        )
        .unwrap();

        let pat_inverso = consultar_patrimonio(
            &repo_inverso,
            &reloj,
            ConsultarPatrimonioEntrada {
                fecha_consulta: Some("2026-10-20".into()),
            },
        )
        .unwrap();

        assert_eq!(pat_directo.total_consolidado.as_deref(), Some("1350.00"));
        assert_eq!(pat_directo.total_consolidado, pat_inverso.total_consolidado);
    }
}
