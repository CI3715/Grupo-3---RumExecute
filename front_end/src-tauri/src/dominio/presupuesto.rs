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
    /// Mes calendario desde el cual rige este presupuesto, en formato `YYYY-MM`.
    pub mes_inicio: String,
}

impl PresupuestoMensual {
    /// Crea y valida un presupuesto mensual.
    /// Si `umbral_porcentaje` es `None`, usa `UMBRAL_POR_DEFECTO` (80).
    pub fn nuevo(
        categoria: &Categoria,
        monto_limite: Decimal,
        umbral_porcentaje: Option<u8>,
        mes_inicio: impl Into<String>,
    ) -> Result<Self, ErrorDominio> {
        if categoria.tipo != TipoCategoria::Gasto {
            return Err(ErrorDominio::categoria_invalida(
                "Solo se pueden definir presupuestos sobre categorías de gasto.",
            ));
        }

        validar_monto_limite(monto_limite)?;

        let umbral = umbral_porcentaje.unwrap_or(UMBRAL_POR_DEFECTO);
        validar_umbral(umbral)?;

        let mes_inicio = mes_inicio.into().trim().to_string();
        validar_mes_yyyy_mm(&mes_inicio)?;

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

    /// Indica si este presupuesto aplica al mes `mes` (`YYYY-MM`).
    pub fn aplica_a_mes(&self, mes: &str) -> bool {
        mes >= self.mes_inicio.as_str()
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

pub fn validar_mes_yyyy_mm(mes: &str) -> Result<(), ErrorDominio> {
    let bytes = mes.as_bytes();
    let formato_valido = bytes.len() == 7
        && bytes[4] == b'-'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..].iter().all(|b| b.is_ascii_digit());

    if !formato_valido {
        return Err(ErrorDominio::new(
            "mes_inicio",
            "El mes debe tener el formato YYYY-MM.",
        ));
    }

    let mes_num: u8 = mes[5..7].parse().unwrap_or(0);
    if !(1..=12).contains(&mes_num) {
        return Err(ErrorDominio::new(
            "mes_inicio",
            "El mes debe estar entre 01 y 12.",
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

    #[test]
    fn presupuesto_valido_usa_umbral_80_por_defecto() {
        let p = PresupuestoMensual::nuevo(&cat_gasto(), Decimal::new(50000, 2), None, "2026-12")
            .unwrap();
        assert_eq!(p.umbral_porcentaje, 80);
        assert_eq!(p.id_categoria, "alimentacion");
        assert!(p.aplica_a_mes("2026-12"));
        assert!(p.aplica_a_mes("2027-01"));
        assert!(!p.aplica_a_mes("2026-11"));
    }

    #[test]
    fn rechaza_categoria_de_ingreso() {
        let err =
            PresupuestoMensual::nuevo(&cat_ingreso(), Decimal::new(100, 0), None, "2026-12")
                .unwrap_err();
        assert_eq!(err.campo, "categoria");
        assert!(!err.mensaje.contains("INV-") && !err.mensaje.contains("RF-"));
    }

    #[test]
    fn rechaza_limite_cero_o_negativo_indicando_campo() {
        for limite in [Decimal::ZERO, Decimal::new(-10, 0)] {
            let err = PresupuestoMensual::nuevo(&cat_gasto(), limite, None, "2026-12").unwrap_err();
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
                "2026-12",
            )
            .unwrap_err();
            assert_eq!(err.campo, "umbral_porcentaje");
        }
    }

    #[test]
    fn rechaza_mes_invalido_indicando_campo() {
        for mes in ["2026-00", "2026-13", "26-12", "2026/12", ""] {
            let err = PresupuestoMensual::nuevo(&cat_gasto(), Decimal::new(100, 0), None, mes)
                .unwrap_err();
            assert_eq!(err.campo, "mes_inicio");
        }
    }

    #[test]
    fn evalua_estados_exactos_con_decimal() {
        let p = PresupuestoMensual::nuevo(&cat_gasto(), Decimal::new(100, 0), Some(80), "2026-12")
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