use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::categoria::{Categoria, TipoCategoria};
use super::errores::ErrorDominio;

/// Umbral de aviso por defecto cuando el usuario no indica uno (RF-PRE-01).
pub const UMBRAL_POR_DEFECTO: u8 = 80;

/// Estado exacto de consumo de un presupuesto mensual (RF-PRE-02, INV-03).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum EstadoPresupuesto {
    EnOrden,
    CercaDelLimite,
    Excedido { monto_excedido: Decimal },
}

/// Presupuesto mensual definido sobre una categoría o subcategoría de gasto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresupuestoMensual {
    pub id_categoria: String,
    pub monto_limite: Decimal,
    pub umbral_porcentaje: u8,
    /// Primer día del mes calendario desde el cual rige este presupuesto.
    pub mes_inicio: NaiveDate,
}

impl PresupuestoMensual {
    /// Crea y valida un presupuesto mensual.
    /// Si `umbral_porcentaje` es `None`, usa `UMBRAL_POR_DEFECTO` (80).
    pub fn nuevo(
        categoria: &Categoria,
        monto_limite: Decimal,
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

    /// Evalúa el estado exacto del presupuesto dado un monto `gastado` en moneda base.
    pub fn evaluar_estado(&self, gastado: Decimal) -> EstadoPresupuesto {
        evaluar_estado_presupuesto(gastado, self.monto_limite, self.umbral_porcentaje)
    }

    /// Indica si este presupuesto aplica al mes de `fecha`.
    pub fn aplica_a_mes(&self, fecha: NaiveDate) -> bool {
        (fecha.year(), fecha.month()) >= (self.mes_inicio.year(), self.mes_inicio.month())
    }
}

pub fn validar_monto_limite(monto_limite: Decimal) -> Result<(), ErrorDominio> {
    if monto_limite <= Decimal::ZERO {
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

/// Compara `gastado` contra `umbral` y `monto_limite` con aritmética decimal exacta (INV-03).
pub fn evaluar_estado_presupuesto(
    gastado: Decimal,
    monto_limite: Decimal,
    umbral_porcentaje: u8,
) -> EstadoPresupuesto {
    if gastado > monto_limite {
        return EstadoPresupuesto::Excedido {
            monto_excedido: gastado - monto_limite,
        };
    }

    let monto_umbral = (monto_limite * Decimal::from(umbral_porcentaje)) / Decimal::from(100);
    if gastado >= monto_umbral {
        EstadoPresupuesto::CercaDelLimite
    } else {
        EstadoPresupuesto::EnOrden
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat_gasto() -> Categoria {
        Categoria::nueva("alimentacion", "Alimentación", TipoCategoria::Gasto).unwrap()
    }

    fn cat_ingreso() -> Categoria {
        Categoria::nueva("salario", "Salario", TipoCategoria::Ingreso).unwrap()
    }

    fn fecha(anio: i32, mes: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
    }

    #[test]
    fn presupuesto_valido_usa_umbral_80_por_defecto() {
        let p = PresupuestoMensual::nuevo(
            &cat_gasto(),
            Decimal::new(50000, 2),
            None,
            fecha(2026, 12, 15),
        )
        .unwrap();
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
        let err = PresupuestoMensual::nuevo(
            &cat_ingreso(),
            Decimal::new(100, 0),
            None,
            fecha(2026, 12, 1),
        )
        .unwrap_err();
        assert_eq!(err.campo, "categoria");
        assert!(!err.mensaje.contains("INV-") && !err.mensaje.contains("RF-"));
    }

    #[test]
    fn rechaza_limite_cero_o_negativo_indicando_campo() {
        for limite in [Decimal::ZERO, Decimal::new(-10, 0)] {
            let err =
                PresupuestoMensual::nuevo(&cat_gasto(), limite, None, fecha(2026, 12, 1))
                    .unwrap_err();
            assert_eq!(err.campo, "monto_limite");
        }
    }

    #[test]
    fn rechaza_umbral_fuera_de_rango_indicando_campo() {
        for umbral in [0, 100, 255] {
            let err = PresupuestoMensual::nuevo(
                &cat_gasto(),
                Decimal::new(100, 0),
                Some(umbral),
                fecha(2026, 12, 1),
            )
            .unwrap_err();
            assert_eq!(err.campo, "umbral_porcentaje");
        }
    }

    #[test]
    fn evalua_estados_exactos_con_decimal() {
        let p = PresupuestoMensual::nuevo(
            &cat_gasto(),
            Decimal::new(100, 0),
            Some(80),
            fecha(2026, 12, 1),
        )
        .unwrap();

        // < 80 -> EnOrden (incluye 79.99)
        assert_eq!(
            p.evaluar_estado(Decimal::new(7999, 2)),
            EstadoPresupuesto::EnOrden
        );
        // >= 80 y <= 100 -> CercaDelLimite (incluye bordes exactos 80.00 y 100.00)
        assert_eq!(
            p.evaluar_estado(Decimal::new(8000, 2)),
            EstadoPresupuesto::CercaDelLimite
        );
        assert_eq!(
            p.evaluar_estado(Decimal::new(10000, 2)),
            EstadoPresupuesto::CercaDelLimite
        );
        // > 100 -> Excedido con diferencia exacta (100.01 -> excedido 0.01)
        assert_eq!(
            p.evaluar_estado(Decimal::new(10001, 2)),
            EstadoPresupuesto::Excedido {
                monto_excedido: Decimal::new(1, 2)
            }
        );
    }
}