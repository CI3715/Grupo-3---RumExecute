use serde::{Deserialize, Serialize};
use chrono::{DateTime, NaiveDate, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AsignarCuentaGrupoEntrada {
    pub grupo_id: String,
    pub cuenta_id: String,
    pub moneda_cuenta: String,
    pub moneda_grupo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoAsignarCuentaDto {
    pub grupo_id: String,
    pub cuenta_id: String,
    pub partes_aplicadas: usize,
}

pub trait RepositorioAsignacionCuenta: Send + Sync {
    fn existe_tasa_directa_vigente(
        &self,
        origen: &str,
        destino: &str,
        fecha: NaiveDate,
    ) -> Result<bool, String>;

    fn asignar_y_aplicar_pendientes(
        &mut self,
        grupo_id: &str,
        cuenta_id: &str,
        moneda_cuenta: &str,
        moneda_grupo: &str,
        momento_actual: DateTime<Utc>,
        dispositivo: &str,
    ) -> Result<usize, String>;
}

pub struct AsignarCuentaGrupo<'a> {
    repositorio: &'a mut dyn RepositorioAsignacionCuenta,
}

impl<'a> AsignarCuentaGrupo<'a> {
    pub fn new(repositorio: &'a mut dyn RepositorioAsignacionCuenta) -> Self {
        Self { repositorio }
    }

    pub fn ejecutar(
        &mut self,
        entrada: AsignarCuentaGrupoEntrada,
        momento_actual: DateTime<Utc>,
        dispositivo: &str,
    ) -> Result<ResultadoAsignarCuentaDto, String> {
        if entrada.grupo_id.trim().is_empty() {
            return Err("El id del grupo es obligatorio".into());
        }
        if entrada.cuenta_id.trim().is_empty() {
            return Err("El id de la cuenta es obligatorio".into());
        }

        let moneda_cuenta = entrada.moneda_cuenta.trim().to_uppercase();
        let moneda_grupo = entrada.moneda_grupo.trim().to_uppercase();

        if moneda_cuenta != moneda_grupo {
            let existe_directa = self.repositorio.existe_tasa_directa_vigente(
                &moneda_grupo,
                &moneda_cuenta,
                momento_actual.date_naive(),
            )?;

            if !existe_directa {
                return Err(format!(
                    "No existe una tasa directa vigente de {} a {} para asociar esta cuenta al grupo.",
                    moneda_grupo, moneda_cuenta
                ));
            }
        }

        let aplicadas = self.repositorio.asignar_y_aplicar_pendientes(
            &entrada.grupo_id,
            &entrada.cuenta_id,
            &moneda_cuenta,
            &moneda_grupo,
            momento_actual,
            dispositivo,
        )?;

        Ok(ResultadoAsignarCuentaDto {
            grupo_id: entrada.grupo_id,
            cuenta_id: entrada.cuenta_id,
            partes_aplicadas: aplicadas,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    struct MockRepoAsignacion {
        asignaciones: Vec<(String, String, String, String)>,
        tasas_directas: Vec<(String, String)>,
    }

    impl RepositorioAsignacionCuenta for MockRepoAsignacion {
        fn existe_tasa_directa_vigente(
            &self,
            origen: &str,
            destino: &str,
            _fecha: NaiveDate,
        ) -> Result<bool, String> {
            Ok(self
                .tasas_directas
                .iter()
                .any(|(o, d)| o == origen && d == destino))
        }

        fn asignar_y_aplicar_pendientes(
            &mut self,
            grupo_id: &str,
            cuenta_id: &str,
            moneda_cuenta: &str,
            moneda_grupo: &str,
            _momento: DateTime<Utc>,
            _disp: &str,
        ) -> Result<usize, String> {
            self.asignaciones.push((
                grupo_id.into(),
                cuenta_id.into(),
                moneda_cuenta.into(),
                moneda_grupo.into(),
            ));
            Ok(2) // Simula que aplicó 2 partes que estaban pendientes
        }
    }

    #[test]
    fn test_rechaza_cuenta_con_distinta_moneda_sin_tasa_directa() {
        let mut repo = MockRepoAsignacion {
            asignaciones: vec![],
            tasas_directas: vec![("VES".into(), "USD".into())], // Solo inversa
        };
        let mut caso_uso = AsignarCuentaGrupo::new(&mut repo);

        let res = caso_uso.ejecutar(
            AsignarCuentaGrupoEntrada {
                grupo_id: "g-1".into(),
                cuenta_id: "c-bs".into(),
                moneda_cuenta: "VES".into(),
                moneda_grupo: "USD".into(),
            },
            Utc.with_ymd_and_hms(2026, 11, 22, 10, 0, 0)
                .single()
                .unwrap(),
            "app-desktop",
        );

        assert!(res.is_err());
        assert!(res.unwrap_err().contains("tasa directa"));
        assert_eq!(repo.asignaciones.len(), 0);
    }

    #[test]
    fn test_acepta_cuenta_con_distinta_moneda_si_existe_tasa_directa() {
        let mut repo = MockRepoAsignacion {
            asignaciones: vec![],
            tasas_directas: vec![("USD".into(), "VES".into())],
        };
        let mut caso_uso = AsignarCuentaGrupo::new(&mut repo);

        let res = caso_uso
            .ejecutar(
                AsignarCuentaGrupoEntrada {
                    grupo_id: "g-1".into(),
                    cuenta_id: "c-bs".into(),
                    moneda_cuenta: "VES".into(),
                    moneda_grupo: "USD".into(),
                },
                Utc.with_ymd_and_hms(2026, 11, 22, 10, 0, 0)
                    .single()
                    .unwrap(),
                "app-desktop",
            )
            .unwrap();

        assert_eq!(res.partes_aplicadas, 2);
        assert_eq!(repo.asignaciones.len(), 1);
        assert_eq!(repo.asignaciones[0].2, "VES");
        assert_eq!(repo.asignaciones[0].3, "USD");
    }

    #[test]
    fn test_misma_moneda_asigna_y_aplica_pendientes() {
        let mut repo = MockRepoAsignacion {
            asignaciones: vec![],
            tasas_directas: vec![],
        };
        let mut caso_uso = AsignarCuentaGrupo::new(&mut repo);

        let res = caso_uso
            .ejecutar(
                AsignarCuentaGrupoEntrada {
                    grupo_id: "g-1".into(),
                    cuenta_id: "c-usd".into(),
                    moneda_cuenta: "USD".into(),
                    moneda_grupo: "USD".into(),
                },
                Utc.with_ymd_and_hms(2026, 11, 22, 10, 0, 0)
                    .single()
                    .unwrap(),
                "app-desktop",
            )
            .unwrap();

        assert_eq!(res.partes_aplicadas, 2);
        assert_eq!(repo.asignaciones.len(), 1);
    }
}