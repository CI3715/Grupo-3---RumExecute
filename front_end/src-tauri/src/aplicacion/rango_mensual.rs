use chrono::{Datelike, Duration, NaiveDate};

use crate::dominio::errores::ErrorDominio;

pub(crate) fn resolver_rango_mensual(
    mes_inicio: Option<&str>,
    mes_fin: Option<&str>,
    hoy: NaiveDate,
) -> Result<(NaiveDate, NaiveDate), ErrorDominio> {
    let inicio_defecto = primer_dia_mes(hoy.year(), hoy.month() as i32 - 12)?;
    let fecha_inicio = match mes_inicio.map(str::trim).filter(|s| !s.is_empty()) {
        Some(mes) => parsear_mes(mes, "mes_inicio")?,
        None => inicio_defecto,
    };

    let fecha_fin = match mes_fin.map(str::trim).filter(|s| !s.is_empty()) {
        Some(mes) => {
            let primer_dia = parsear_mes(mes, "mes_fin")?;
            let ultimo_dia = ultimo_dia_mes(primer_dia);
            if ultimo_dia > hoy {
                if primer_dia.year() == hoy.year() && primer_dia.month() == hoy.month() {
                    hoy
                } else {
                    return Err(ErrorDominio::new(
                        "mes_fin",
                        "El mes final no puede estar en el futuro.",
                    ));
                }
            } else {
                ultimo_dia
            }
        }
        None => hoy,
    };

    if fecha_inicio > hoy {
        return Err(ErrorDominio::new(
            "mes_inicio",
            "El mes inicial no puede estar en el futuro.",
        ));
    }

    if fecha_inicio > fecha_fin {
        return Err(ErrorDominio::new(
            "mes_inicio",
            "El mes de inicio no puede ser posterior al mes final.",
        ));
    }

    Ok((fecha_inicio, fecha_fin))
}

pub(crate) fn parsear_mes(valor: &str, campo: &str) -> Result<NaiveDate, ErrorDominio> {
    let partes: Vec<&str> = valor.split('-').collect();
    if partes.len() != 2 || partes[0].len() != 4 || partes[1].len() != 2 {
        return Err(ErrorDominio::new(
            campo,
            "El mes debe tener el formato YYYY-MM y ser válido.",
        ));
    }

    NaiveDate::parse_from_str(&format!("{valor}-01"), "%Y-%m-%d")
        .map_err(|_| ErrorDominio::new(campo, "El mes debe tener el formato YYYY-MM y ser válido."))
}

pub(crate) fn meses_del_rango(inicio: NaiveDate, fin: NaiveDate) -> Vec<(i32, u32)> {
    let mut actual = inicio.year() * 12 + inicio.month() as i32 - 1;
    let ultimo = fin.year() * 12 + fin.month() as i32 - 1;
    let mut meses = Vec::new();

    while actual <= ultimo {
        meses.push((actual.div_euclid(12), actual.rem_euclid(12) as u32 + 1));
        actual += 1;
    }

    meses
}

pub(crate) fn ultimo_dia_mes(primer_dia: NaiveDate) -> NaiveDate {
    let siguiente_mes = if primer_dia.month() == 12 {
        NaiveDate::from_ymd_opt(primer_dia.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(primer_dia.year(), primer_dia.month() + 1, 1)
    }
    .unwrap_or(primer_dia);

    siguiente_mes - Duration::days(1)
}

fn primer_dia_mes(anio: i32, mes_desplazado: i32) -> Result<NaiveDate, ErrorDominio> {
    let indice = anio * 12 + mes_desplazado;
    let anio_resultado = indice.div_euclid(12);
    let mes_resultado = indice.rem_euclid(12) as u32 + 1;

    NaiveDate::from_ymd_opt(anio_resultado, mes_resultado, 1)
        .ok_or_else(|| ErrorDominio::new("mes_inicio", "No se pudo determinar el rango mensual."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limita_el_mes_actual_a_hoy_y_rechaza_meses_futuros() {
        let hoy = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let rango = resolver_rango_mensual(Some("2026-12"), Some("2026-12"), hoy).unwrap();
        assert_eq!(
            rango,
            (NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(), hoy)
        );

        assert!(resolver_rango_mensual(Some("2027-01"), Some("2027-01"), hoy).is_err());
    }

    #[test]
    fn rango_por_defecto_contiene_doce_meses_hasta_hoy() {
        let hoy = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let (inicio, fin) = resolver_rango_mensual(None, None, hoy).unwrap();
        assert_eq!(inicio, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
        assert_eq!(fin, hoy);
        assert_eq!(meses_del_rango(inicio, fin).len(), 12);
    }
}
