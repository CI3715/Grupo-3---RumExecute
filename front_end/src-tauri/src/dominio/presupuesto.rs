use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::categoria::{Categoria, TipoCategoria};
use super::errores::ErrorDominio;
use super::monto::Monto;

/// Umbral de aviso por defecto cuando el usuario no indica uno (RF-PRE-01).
pub const UMBRAL_POR_DEFECTO: u8 = 80;

/// Estado exacto de consumo de un presupuesto mensual (RF-PRE-02, INV-03).
/// El monto excedido lleva su moneda (INV-01).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum EstadoPresupuesto {
    EnOrden,
    CercaDelLimite,
    Excedido { monto_excedido: Monto },
}

/// Presupuesto mensual sobre una categoría o subcategoría de gasto.
/// El límite es un `Monto`: conserva la moneda en que se definió aunque
/// después cambie la moneda base (RF-CAM-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresupuestoMensual {
    pub id_categoria: String,
    pub monto_limite: Monto,
    pub umbral_porcentaje: u8,
    /// Primer día del mes calendario desde el cual rige este presupuesto.
    pub mes_inicio: NaiveDate,
}

impl PresupuestoMensual {
    /// Crea y valida un presupuesto mensual.
    /// Si `umbral_porcentaje` es `None`, usa `UMBRAL_POR_DEFECTO` (80).
    pub fn nuevo(
        categoria: &Categoria,
        monto_limite: Monto,
        umbral_porcentaje: Option<u8>,
        mes_inicio: NaiveDate,
    ) -> Result<Self, ErrorDominio> {
        if categoria.tipo != TipoCategoria::Gasto {
            return Err(ErrorDominio::categoria_invalida(
                "Solo se pueden definir presupuestos sobre categorías de gasto.",
            ));
        }

        validar_monto_limite(monto_limite)?;

        let umbral = umbral_porcentaje.unwrap_or(UMBRAL_POR_DEFECTO);
        validar_umbral(umbral)?;

        let mes_inicio = mes_inicio.with_day(1).unwrap_or(mes_inicio);

        Ok(Self {
            id_categoria: categoria.id.clone(),
            monto_limite,
            umbral_porcentaje: umbral,
            mes_inicio,
        })
    }

    /// Evalúa el estado dado lo `gastado`. El gasto debe venir ya valorado
    /// en la moneda del límite; si no, se rechaza (nunca se comparan monedas distintas).
    pub fn evaluar_estado(&self, gastado: Monto) -> Result<EstadoPresupuesto, ErrorDominio> {
        evaluar_estado_presupuesto(gastado, self.monto_limite, self.umbral_porcentaje)
    }

    /// Indica si este presupuesto aplica al mes de `fecha`.
    pub fn aplica_a_mes(&self, fecha: NaiveDate) -> bool {
        (fecha.year(), fecha.month()) >= (self.mes_inicio.year(), self.mes_inicio.month())
    }
}

pub fn validar_monto_limite(monto_limite: Monto) -> Result<(), ErrorDominio> {
    if monto_limite.cantidad <= Decimal::ZERO {
        return Err(ErrorDominio::new(
            "monto_limite",
            "El monto límite del presupuesto debe ser mayor a cero.",
        ));
    }
    Ok(())
}

pub fn validar_umbral(umbral_porcentaje: u8) -> Result<(), ErrorDominio> {
    if !(1..=99).contains(&umbral_porcentaje) {
        return Err(ErrorDominio::new(
            "umbral_porcentaje",
            "El umbral de aviso debe estar entre 1 y 99.",
        ));
    }
    Ok(())
}

/// Compara `gastado` contra el umbral y el límite con decimales exactos (INV-03).
/// Rechaza monedas distintas en lugar de convertir en silencio (INV-02).
pub fn evaluar_estado_presupuesto(
    gastado: Monto,
    monto_limite: Monto,
    umbral_porcentaje: u8,
) -> Result<EstadoPresupuesto, ErrorDominio> {
    if gastado.moneda != monto_limite.moneda {
        return Err(ErrorDominio::new(
            "moneda",
            format!(
                "El gasto está en {} y el límite en {}; falta convertir el gasto a la moneda del límite.",
                gastado.moneda.as_str(),
                monto_limite.moneda.as_str()
            ),
        ));
    }

    if gastado.cantidad > monto_limite.cantidad {
        return Ok(EstadoPresupuesto::Excedido {
            monto_excedido: Monto::new(
                gastado.cantidad - monto_limite.cantidad,
                monto_limite.moneda,
            ),
        });
    }

    let monto_umbral =
        (monto_limite.cantidad * Decimal::from(umbral_porcentaje)) / Decimal::from(100);
    if gastado.cantidad >= monto_umbral {
        Ok(EstadoPresupuesto::CercaDelLimite)
    } else {
        Ok(EstadoPresupuesto::EnOrden)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::moneda::CodigoMoneda;

    fn cat_gasto() -> Categoria {
        Categoria::nueva("alimentacion", "Alimentación", TipoCategoria::Gasto).unwrap()
    }

    fn cat_ingreso() -> Categoria {
        Categoria::nueva("salario", "Salario", TipoCategoria::Ingreso).unwrap()
    }

    fn fecha(anio: i32, mes: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
    }

    /// Monto en VES a partir de céntimos: ves(10000) = 100,00 Bs.
    fn ves(centimos: i64) -> Monto {
        Monto::new(Decimal::new(centimos, 2), CodigoMoneda::VES)
    }

    fn usd(centimos: i64) -> Monto {
        Monto::new(Decimal::new(centimos, 2), CodigoMoneda::USD)
    }

    #[test]
    fn presupuesto_valido_usa_umbral_80_por_defecto() {
        let p =
            PresupuestoMensual::nuevo(&cat_gasto(), ves(50000), None, fecha(2026, 12, 15)).unwrap();
        assert_eq!(p.umbral_porcentaje, 80);
        assert_eq!(p.id_categoria, "alimentacion");
        assert_eq!(p.mes_inicio, fecha(2026, 12, 1));
        assert!(p.aplica_a_mes(fecha(2026, 12, 1)));
        assert!(p.aplica_a_mes(fecha(2026, 12, 20)));
        assert!(p.aplica_a_mes(fecha(2027, 1, 5)));
        assert!(!p.aplica_a_mes(fecha(2026, 11, 30)));
    }

    #[test]
    fn rechaza_categoria_de_ingreso() {
        let err = PresupuestoMensual::nuevo(&cat_ingreso(), ves(10000), None, fecha(2026, 12, 1))
            .unwrap_err();
        assert_eq!(err.campo, "categoria");
        assert!(!err.mensaje.contains("INV-") && !err.mensaje.contains("RF-"));
    }

    #[test]
    fn rechaza_limite_cero_o_negativo_indicando_campo() {
        for limite in [ves(0), ves(-1000)] {
            let err = PresupuestoMensual::nuevo(&cat_gasto(), limite, None, fecha(2026, 12, 1))
                .unwrap_err();
            assert_eq!(err.campo, "monto_limite");
        }
    }

    #[test]
    fn rechaza_umbral_fuera_de_rango_indicando_campo() {
        for umbral in [0, 100, 255] {
            let err = PresupuestoMensual::nuevo(
                &cat_gasto(),
                ves(10000),
                Some(umbral),
                fecha(2026, 12, 1),
            )
            .unwrap_err();
            assert_eq!(err.campo, "umbral_porcentaje");
        }
    }

    #[test]
    fn evalua_estados_exactos_con_decimal() {
        let p = PresupuestoMensual::nuevo(&cat_gasto(), ves(10000), Some(80), fecha(2026, 12, 1))
            .unwrap();

        // < 80 -> EnOrden (incluye 79,99)
        assert_eq!(
            p.evaluar_estado(ves(7999)).unwrap(),
            EstadoPresupuesto::EnOrden
        );
        // bordes exactos 80,00 y 100,00 -> CercaDelLimite
        assert_eq!(
            p.evaluar_estado(ves(8000)).unwrap(),
            EstadoPresupuesto::CercaDelLimite
        );
        assert_eq!(
            p.evaluar_estado(ves(10000)).unwrap(),
            EstadoPresupuesto::CercaDelLimite
        );
        // 100,01 -> Excedido por 0,01 en la moneda del límite
        assert_eq!(
            p.evaluar_estado(ves(10001)).unwrap(),
            EstadoPresupuesto::Excedido {
                monto_excedido: ves(1)
            }
        );
    }

    #[test]
    fn el_presupuesto_conserva_la_moneda_en_que_se_definio() {
        let p =
            PresupuestoMensual::nuevo(&cat_gasto(), usd(5000), None, fecha(2026, 12, 1)).unwrap();
        assert_eq!(p.monto_limite.moneda, CodigoMoneda::USD);
        assert_eq!(p.monto_limite.cantidad, Decimal::new(5000, 2));
    }

    #[test]
    fn gasto_en_otra_moneda_es_rechazado_sin_convertir() {
        let p =
            PresupuestoMensual::nuevo(&cat_gasto(), usd(5000), None, fecha(2026, 12, 1)).unwrap();
        let err = p.evaluar_estado(ves(5000)).unwrap_err();
        assert_eq!(err.campo, "moneda");
        assert!(err.mensaje.contains("USD") && err.mensaje.contains("VES"));
        assert!(!err.mensaje.contains("INV-") && !err.mensaje.contains("RF-"));
    }

    #[test]
    fn presupuestos_de_distintos_meses_conservan_cada_uno_su_moneda() {
        let antes = PresupuestoMensual::nuevo(&cat_gasto(), ves(6000000), None, fecha(2026, 11, 1))
            .unwrap();
        let despues =
            PresupuestoMensual::nuevo(&cat_gasto(), usd(5000), None, fecha(2026, 12, 1)).unwrap();
        assert_eq!(antes.monto_limite.moneda, CodigoMoneda::VES);
        assert_eq!(despues.monto_limite.moneda, CodigoMoneda::USD);
    }
}
