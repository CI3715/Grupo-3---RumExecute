use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::cuenta::Cuenta;
use super::errores::ErrorDominio;
use super::moneda::CodigoMoneda;
use super::tasa_cambio::HistorialTasas;

/// Asociación local entre un grupo compartido y una cuenta personal.
///
/// Esta información nunca debe enviarse al servidor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsociacionGrupoCuenta {
    pub grupo_id: String,
    pub cuenta_id: String,
}

impl AsociacionGrupoCuenta {
    /// Crea una asociación validando que la moneda de la cuenta coincida con la del grupo
    /// o que exista una tasa directa vigente `moneda_grupo -> cuenta.moneda`.
    pub fn nueva(
        grupo_id: impl Into<String>,
        moneda_grupo: CodigoMoneda,
        cuenta: &Cuenta,
        fecha_consulta: NaiveDate,
        historial: &HistorialTasas,
    ) -> Result<Self, ErrorDominio> {
        let grupo_id = grupo_id.into();

        if grupo_id.trim().is_empty() {
            return Err(ErrorDominio::new(
                "grupo_id",
                "El identificador del grupo no puede estar vacío.",
            ));
        }

        if cuenta.id.trim().is_empty() {
            return Err(ErrorDominio::new(
                "cuenta_id",
                "El identificador de la cuenta no puede estar vacío.",
            ));
        }

        cuenta.validar_compatibilidad_grupo(moneda_grupo, fecha_consulta, historial)?;

        Ok(Self {
            grupo_id: grupo_id.trim().to_string(),
            cuenta_id: cuenta.id.clone(),
        })
    }

    /// Crea una nueva asociación para el mismo grupo,
    /// utilizando otra cuenta personal.
    ///
    /// Los movimientos anteriores permanecen asociados
    /// a las cuentas donde fueron registrados.
    pub fn cambiar_cuenta(
        &self,
        moneda_grupo: CodigoMoneda,
        nueva_cuenta: &Cuenta,
        fecha_consulta: NaiveDate,
        historial: &HistorialTasas,
    ) -> Result<Self, ErrorDominio> {
        Self::nueva(
            &self.grupo_id,
            moneda_grupo,
            nueva_cuenta,
            fecha_consulta,
            historial,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::monto::Monto;
    use crate::dominio::tasa_cambio::TasaCambio;
    use chrono::{TimeZone, Utc};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn fecha() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 22).unwrap()
    }

    fn cuenta(id: &str, moneda: CodigoMoneda) -> Cuenta {
        Cuenta::nueva(
            id,
            "Cuenta personal",
            TipoCuenta::Banco,
            moneda,
            Monto::cero(moneda),
        )
        .unwrap()
    }

    fn historial_con_tasa(origen: CodigoMoneda, destino: CodigoMoneda, valor: &str) -> HistorialTasas {
        let mut historial = HistorialTasas::nuevo();
        let ahora = Utc.with_ymd_and_hms(2026, 11, 22, 12, 0, 0).single().unwrap();
        historial.registrar(
            TasaCambio::nueva(
                origen,
                destino,
                Decimal::from_str(valor).unwrap(),
                fecha(),
                "BCV",
                ahora,
            )
            .unwrap(),
        );
        historial
    }

    #[test]
    fn crea_asociacion_valida() {
        let cuenta = cuenta("cta-1", CodigoMoneda::USD);
        let historial = HistorialTasas::nuevo();

        let asociacion = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta,
            fecha(),
            &historial,
        )
        .unwrap();

        assert_eq!(asociacion.grupo_id, "grupo-1");
        assert_eq!(asociacion.cuenta_id, "cta-1");
    }

    #[test]
    fn rechaza_monedas_distintas_sin_tasa() {
        let cuenta = cuenta("cta-1", CodigoMoneda::EUR);
        let historial = HistorialTasas::nuevo();

        let error = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta,
            fecha(),
            &historial,
        )
        .unwrap_err();

        assert_eq!(error.campo, "moneda");
    }

    #[test]
    fn rechaza_monedas_distintas_con_solo_tasa_inversa() {
        let cuenta = cuenta("cta-1", CodigoMoneda::VES);
        let historial = historial_con_tasa(CodigoMoneda::VES, CodigoMoneda::USD, "0.02");

        let error = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta,
            fecha(),
            &historial,
        )
        .unwrap_err();

        assert_eq!(error.campo, "moneda");
    }

    #[test]
    fn acepta_monedas_distintas_con_tasa_directa() {
        let cuenta = cuenta("cta-ves", CodigoMoneda::VES);
        let historial = historial_con_tasa(CodigoMoneda::USD, CodigoMoneda::VES, "50.00");

        let asociacion = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta,
            fecha(),
            &historial,
        )
        .unwrap();

        assert_eq!(asociacion.grupo_id, "grupo-1");
        assert_eq!(asociacion.cuenta_id, "cta-ves");
    }

    #[test]
    fn rechaza_grupo_vacio() {
        let cuenta = cuenta("cta-1", CodigoMoneda::USD);
        let historial = HistorialTasas::nuevo();

        let error = AsociacionGrupoCuenta::nueva(
            "   ",
            CodigoMoneda::USD,
            &cuenta,
            fecha(),
            &historial,
        )
        .unwrap_err();

        assert_eq!(error.campo, "grupo_id");
    }

    #[test]
    fn permite_cambiar_cuenta() {
        let cuenta_1 = cuenta("cta-1", CodigoMoneda::USD);
        let cuenta_2 = cuenta("cta-2", CodigoMoneda::VES);
        let historial = historial_con_tasa(CodigoMoneda::USD, CodigoMoneda::VES, "50.00");

        let original = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta_1,
            fecha(),
            &historial,
        )
        .unwrap();

        let nueva = original
            .cambiar_cuenta(CodigoMoneda::USD, &cuenta_2, fecha(), &historial)
            .unwrap();

        assert_eq!(original.cuenta_id, "cta-1");
        assert_eq!(nueva.cuenta_id, "cta-2");
        assert_eq!(nueva.grupo_id, original.grupo_id);
    }

    #[test]
    fn rechaza_cambiar_a_cuenta_de_otra_moneda_sin_tasa() {
        let cuenta_1 = cuenta("cta-1", CodigoMoneda::USD);
        let cuenta_2 = cuenta("cta-2", CodigoMoneda::VES);
        let historial = HistorialTasas::nuevo();

        let asociacion = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta_1,
            fecha(),
            &historial,
        )
        .unwrap();

        let error = asociacion
            .cambiar_cuenta(CodigoMoneda::USD, &cuenta_2, fecha(), &historial)
            .unwrap_err();

        assert_eq!(error.campo, "moneda");
        assert_eq!(asociacion.cuenta_id, "cta-1");
    }

    #[test]
    fn serializa_y_deserializa_asociacion() {
        let cuenta = cuenta("cta-1", CodigoMoneda::USD);
        let historial = HistorialTasas::nuevo();

        let asociacion = AsociacionGrupoCuenta::nueva(
            "grupo-1",
            CodigoMoneda::USD,
            &cuenta,
            fecha(),
            &historial,
        )
        .unwrap();

        let json = serde_json::to_string(&asociacion).unwrap();

        let recuperada: AsociacionGrupoCuenta =
            serde_json::from_str(&json).unwrap();

        assert_eq!(recuperada, asociacion);
    }
}
