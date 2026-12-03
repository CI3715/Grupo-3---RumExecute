use rust_decimal::Decimal;
use chrono::{DateTime, Utc, NaiveDate};
use serde::{Deserialize, Serialize};

use super::categoria::{Categoria, TipoCategoria};
use super::cuenta::TipoCuenta;
use super::moneda::CodigoMoneda;
use super::monto::Monto;
use super::movimiento::TipoMovimiento;
use super::tasa_cambio::ParMonedas;
use super::dispositivo::DispositivoId;
use super::errores::ErrorDominio;

/// Datos específicos asociados a la creación de una cuenta en el libro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosCuentaCreada {
    pub id_cuenta: String,
    pub nombre: String,
    pub tipo: TipoCuenta,
    pub moneda: CodigoMoneda,
    pub saldo_inicial: Monto,
}

/// Datos específicos asociados al registro de un movimiento contable (Gasto o Ingreso).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosMovimientoRegistrado {
    pub id_movimiento: String,
    pub id_cuenta: String,
    pub tipo: TipoMovimiento,
    pub monto: Monto,
    pub categoria: Option<Categoria>,
    pub fecha: NaiveDate,
    pub descripcion: String,
}

/// Datos específicos asociados a la corrección inmutable de un movimiento mediante Ajuste (INV-04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosMovimientoCorregido {
    pub id_ajuste: String,
    pub id_cuenta: String,
    pub id_movimiento_original: String,
    pub monto_ajuste: Monto,
    pub monto_original: Monto,
    pub monto_nuevo: Monto,
    pub fecha: NaiveDate,
    pub descripcion: String,
}

/// Datos específicos asociados a la creación de una nueva categoría en el libro contable (RF-LIB-07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosCategoriaCreada {
    pub id_categoria: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_padre: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosCategoriaRenombrada {
    pub id_categoria: String,
    pub nombre_nuevo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosCategoriaArchivada {
    pub id_categoria: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosCategoriaEliminada {
    pub id_categoria: String,
}

/// Datos específicos asociados al registro de una nueva tasa de cambio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosTasaRegistrada {
    pub par_monedas: ParMonedas,
    pub valor: Decimal,
    pub fecha: NaiveDate,
    pub fuente: String,
}

/// Datos específicos asociados a la eliminación lógica de una tasa de cambio registrada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosTasaEliminada {
    pub par_monedas: ParMonedas,
    pub fecha: NaiveDate,
    pub fuente: String,
    #[serde(default)]
    pub id_tasa: Option<String>,
}

/// Datos específicos asociados al cambio de la moneda base de consolidación de la aplicación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosMonedaBaseCambiada {
    pub nueva_moneda: CodigoMoneda,
}

/// Datos específicos asociados a la aplicación inmutable de una parte de gasto de grupo (INV-13, INV-15, RF-COM-10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosGastoDeGrupoAplicado {
    pub id_evento_servidor: String,
    pub id_movimiento: String,
    pub id_cuenta: String,
    pub grupo_id: String,
    pub nombre_grupo: String,
    pub gasto_id: String,
    pub concepto: String,
    pub monto: Monto,
    pub fecha: DateTime<Utc>,
}

/// Datos específicos asociados a la creación de una moneda personalizada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosMonedaCreada {
    pub codigo: CodigoMoneda,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u32,
}

/// Datos asociados a la definición o actualización de un presupuesto mensual (RF-PRE-01).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosPresupuestoDefinido {
    pub id_categoria: String,
    pub monto_limite: Decimal,
    pub umbral_porcentaje: u8,
    pub mes_inicio: NaiveDate,
}

/// Datos asociados a la eliminación de un presupuesto desde `mes_inicio` en adelante.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatosPresupuestoEliminado {
    pub id_categoria: String,
    pub mes_inicio: NaiveDate,
}

/// Evento inmutable del libro contable (Event Sourcing - INV-13, INV-04).
///
/// Cada evento representa un hecho consumado que nunca se modifica ni se borra.
/// Contiene:
/// - `id`: Identificador único e inmutable del evento.
/// - `tipo`: Nombre o clasificador del tipo de evento (ej. "cuenta_creada", "movimiento_registrado", "movimiento_corregido", "categoria_creada").
/// - `momento_registro`: Marca temporal ISO 8601 en UTC del registro del evento.
/// - `dispositivo_origen`: Identificador del dispositivo donde se originó el evento.
/// - `datos`: Carga útil específica de cada clase de evento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "clase_evento")]
pub enum EventoLibro {
    CuentaCreada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosCuentaCreada,
    },
    MovimientoRegistrado {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosMovimientoRegistrado,
    },
    MovimientoCorregido {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosMovimientoCorregido,
    },
    CategoriaCreada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosCategoriaCreada,
    },
    CategoriaRenombrada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosCategoriaRenombrada,
    },
    CategoriaArchivada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosCategoriaArchivada,
    },
    CategoriaEliminada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosCategoriaEliminada,
    },
    PresupuestoDefinido {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosPresupuestoDefinido,
    },
    PresupuestoEliminado {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosPresupuestoEliminado,
    },
    TasaRegistrada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosTasaRegistrada,
    },
    TasaEliminada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosTasaEliminada,
    },
    MonedaBaseCambiada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosMonedaBaseCambiada,
    },
    MonedaCreada {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosMonedaCreada,
    },
    GastoDeGrupoAplicado {
        id: String,
        tipo: String,
        momento_registro: DateTime<Utc>,
        dispositivo_origen: String,
        datos: DatosGastoDeGrupoAplicado,
    },
}

/// Detalle de un evento rechazado durante la fusión o importación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventoRechazado {
    pub id_evento: String,
    pub motivo: String,
}

/// Resumen del resultado de fusionar o importar un lote de eventos (INV-13, INV-14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultadoFusion {
    pub eventos_resultantes: Vec<EventoLibro>,
    pub eventos_nuevos: usize,
    pub eventos_existentes: usize,
    pub eventos_rechazados: Vec<EventoRechazado>,
}

/// Informe consolidado tras ejecutar una sincronización entre dispositivos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InformeSincronizacion {
    pub enviados: usize,
    pub recibidos: usize,
    pub rechazados: Vec<EventoRechazado>,
    pub fecha_ultima_sincronizacion: DateTime<Utc>,
}

impl EventoLibro {
    /// Constructor para un evento de creación de cuenta inmutable.
    pub fn nuevo_cuenta_creada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosCuentaCreada,
    ) -> Self {
        Self::CuentaCreada {
            id: id.into(),
            tipo: "cuenta_creada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento de registro de movimiento (Gasto o Ingreso) inmutable.
    pub fn nuevo_movimiento_registrado(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosMovimientoRegistrado,
    ) -> Self {
        Self::MovimientoRegistrado {
            id: id.into(),
            tipo: "movimiento_registrado".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento de corrección de movimiento mediante Ajuste (INV-04).
    pub fn nuevo_movimiento_corregido(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosMovimientoCorregido,
    ) -> Self {
        Self::MovimientoCorregido {
            id: id.into(),
            tipo: "movimiento_corregido".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento de creación de categoría inmutable (RF-LIB-07).
    pub fn nuevo_categoria_creada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosCategoriaCreada,
    ) -> Self {
        Self::CategoriaCreada {
            id: id.into(),
            tipo: "categoria_creada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    pub fn nuevo_categoria_renombrada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosCategoriaRenombrada,
    ) -> Self {
        Self::CategoriaRenombrada {
            id: id.into(),
            tipo: "categoria_renombrada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    pub fn nuevo_categoria_archivada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosCategoriaArchivada,
    ) -> Self {
        Self::CategoriaArchivada {
            id: id.into(),
            tipo: "categoria_archivada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    pub fn nuevo_categoria_eliminada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosCategoriaEliminada,
    ) -> Self {
        Self::CategoriaEliminada {
            id: id.into(),
            tipo: "categoria_eliminada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para la definición o actualización de un presupuesto mensual (RF-PRE-01).
    pub fn nuevo_presupuesto_definido(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosPresupuestoDefinido,
    ) -> Self {
        Self::PresupuestoDefinido {
            id: id.into(),
            tipo: "presupuesto_definido".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para la eliminación de un presupuesto mensual desde un mes dado.
    pub fn nuevo_presupuesto_eliminado(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosPresupuestoEliminado,
    ) -> Self {
        Self::PresupuestoEliminado {
            id: id.into(),
            tipo: "presupuesto_eliminado".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento de registro de tasa nueva
    pub fn nuevo_tasa_registrada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosTasaRegistrada,
    ) -> Self {
        Self::TasaRegistrada {
            id: id.into(),
            tipo: "tasa_registrada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }
    

    /// Constructor para un evento de eliminación de tasa nueva
    pub fn nuevo_tasa_eliminada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosTasaEliminada,
    ) -> Self {
        Self::TasaEliminada {
            id: id.into(),
            tipo: "tasa_eliminada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento de cambio de moneda base
    pub fn nuevo_moneda_base_cambiada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosMonedaBaseCambiada,
    ) -> Self {
        Self::MonedaBaseCambiada {
            id: id.into(),
            tipo: "moneda_base_cambiada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento de creación de moneda
    pub fn nuevo_moneda_creada(
        id: impl Into<String>,
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosMonedaCreada,
    ) -> Self {
        Self::MonedaCreada {
            id: id.into(),
            tipo: "moneda_creada".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        }
    }

    /// Constructor para un evento inmutable de parte de gasto de grupo aplicada (RF-COM-10, INV-13, INV-15).
    pub fn nuevo_gasto_de_grupo_aplicado(
        momento_registro: impl Into<DateTime<Utc>>,
        dispositivo_origen: impl Into<String>,
        datos: DatosGastoDeGrupoAplicado,
    ) -> Result<Self, ErrorDominio> {
        let id_servidor = datos.id_evento_servidor.trim();
        if id_servidor.is_empty() {
            return Err(ErrorDominio::evento_invalido(
                "El id_evento_servidor no puede estar vacío.",
            ));
        }

        Ok(Self::GastoDeGrupoAplicado {
            id: format!("gasto_grupo:{}", id_servidor),
            tipo: "gasto_de_grupo_aplicado".to_string(),
            momento_registro: momento_registro.into(),
            dispositivo_origen: dispositivo_origen.into(),
            datos,
        })
    }

    /// Deriva de forma determinista el `id_movimiento` local a partir del `id_evento_servidor`,
    /// garantizando que dos dispositivos que descargan la misma parte de gasto de grupo
    /// produzcan exactamente el mismo contenido (INV-13, INV-14).
    pub fn id_movimiento_gasto_grupo(id_evento_servidor: &str) -> String {
        format!("mov_grupo:{}", id_evento_servidor.trim())
    }

    /// Retorna el ID único del evento.
    pub fn id(&self) -> &str {
        match self {
            EventoLibro::CuentaCreada { id, .. }
            | EventoLibro::MovimientoRegistrado { id, .. }
            | EventoLibro::MovimientoCorregido { id, .. }
            | EventoLibro::CategoriaCreada { id, .. }
            | EventoLibro::CategoriaRenombrada { id, .. }
            | EventoLibro::CategoriaArchivada { id, .. }
            | EventoLibro::CategoriaEliminada { id, .. }
            | EventoLibro::PresupuestoDefinido { id, .. }
            | EventoLibro::PresupuestoEliminado { id, .. }
            | EventoLibro::TasaRegistrada { id, .. }
            | EventoLibro::TasaEliminada { id, .. }
            | EventoLibro::MonedaBaseCambiada { id, .. }
            | EventoLibro::MonedaCreada { id, .. }
            | EventoLibro::GastoDeGrupoAplicado { id, .. } => id,
        }
    }

    /// Retorna el tipo de evento en texto descriptivo.
    pub fn tipo(&self) -> &str {
        match self {
            EventoLibro::CuentaCreada { tipo, .. }
            | EventoLibro::MovimientoRegistrado { tipo, .. }
            | EventoLibro::MovimientoCorregido { tipo, .. }
            | EventoLibro::CategoriaCreada { tipo, .. }
            | EventoLibro::CategoriaRenombrada { tipo, .. }
            | EventoLibro::CategoriaArchivada { tipo, .. }
            | EventoLibro::CategoriaEliminada { tipo, .. }
            | EventoLibro::PresupuestoDefinido { tipo, .. }
            | EventoLibro::PresupuestoEliminado { tipo, .. }
            | EventoLibro::TasaRegistrada { tipo, .. }
            | EventoLibro::TasaEliminada { tipo, .. }
            | EventoLibro::MonedaBaseCambiada { tipo, .. }
            | EventoLibro::MonedaCreada { tipo, .. }
            | EventoLibro::GastoDeGrupoAplicado { tipo, .. } => tipo,
        }
    }

    /// Retorna el momento de registro (ISO 8601).
    pub fn momento_registro(&self) -> &DateTime<Utc> {
        match self {
            EventoLibro::CuentaCreada {
                momento_registro, ..
            }
            | EventoLibro::MovimientoRegistrado {
                momento_registro, ..
            }
            | EventoLibro::MovimientoCorregido {
                momento_registro, ..
            }
            | EventoLibro::CategoriaCreada {
                momento_registro, ..
            }
            | EventoLibro::CategoriaRenombrada {
                momento_registro, ..
            }
            | EventoLibro::CategoriaArchivada {
                momento_registro, ..
            }
            | EventoLibro::CategoriaEliminada {
                momento_registro, ..
            }
            | EventoLibro::PresupuestoDefinido {
                momento_registro, ..
            }
            | EventoLibro::PresupuestoEliminado {
                momento_registro, ..
            }
            | EventoLibro::TasaRegistrada {
                momento_registro, ..
            }
            | EventoLibro::TasaEliminada {
                momento_registro, ..
            }
            | EventoLibro::MonedaBaseCambiada {
                momento_registro, ..
            }
            | EventoLibro::MonedaCreada {
                momento_registro, ..
            }
            | EventoLibro::GastoDeGrupoAplicado {
                momento_registro, ..
            } => momento_registro,
        }
    }

    /// Retorna el dispositivo origen donde se originó el evento.
    pub fn dispositivo_origen(&self) -> &str {
        match self {
            EventoLibro::CuentaCreada {
                dispositivo_origen, ..
            }
            | EventoLibro::MovimientoRegistrado {
                dispositivo_origen, ..
            }
            | EventoLibro::MovimientoCorregido {
                dispositivo_origen, ..
            }
            | EventoLibro::CategoriaCreada {
                dispositivo_origen, ..
            }
            | EventoLibro::CategoriaRenombrada {
                dispositivo_origen, ..
            }
            | EventoLibro::CategoriaArchivada {
                dispositivo_origen, ..
            }
            | EventoLibro::CategoriaEliminada {
                dispositivo_origen, ..
            }
            | EventoLibro::PresupuestoDefinido {
                dispositivo_origen, ..
            }
            | EventoLibro::PresupuestoEliminado {
                dispositivo_origen, ..
            }
            | EventoLibro::TasaRegistrada {
                dispositivo_origen, ..
            }
            | EventoLibro::TasaEliminada {
                dispositivo_origen, ..
            }
            | EventoLibro::MonedaBaseCambiada {
                dispositivo_origen, ..
            }
            | EventoLibro::MonedaCreada {
                dispositivo_origen, ..
            }
            | EventoLibro::GastoDeGrupoAplicado {
                dispositivo_origen, ..
            } => dispositivo_origen,
        }
    }

    /// Retorna el identificador de la cuenta afectada por el evento, si aplica.
    pub fn id_cuenta(&self) -> Option<&str> {
        match self {
            EventoLibro::CuentaCreada { datos, .. } => Some(&datos.id_cuenta),
            EventoLibro::MovimientoRegistrado { datos, .. } => Some(&datos.id_cuenta),
            EventoLibro::MovimientoCorregido { datos, .. } => Some(&datos.id_cuenta),
            EventoLibro::GastoDeGrupoAplicado { datos, .. } => Some(&datos.id_cuenta),
            EventoLibro::CategoriaCreada { .. }
            | EventoLibro::CategoriaRenombrada { .. }
            | EventoLibro::CategoriaArchivada { .. }
            | EventoLibro::CategoriaEliminada { .. }
            | EventoLibro::PresupuestoDefinido { .. }
            | EventoLibro::PresupuestoEliminado { .. }
            | EventoLibro::TasaRegistrada { .. }
            | EventoLibro::TasaEliminada { .. }
            | EventoLibro::MonedaBaseCambiada { .. }
            | EventoLibro::MonedaCreada { .. } => None,
        }
    }

    // Función inútil porque por fin convertimos fechas de str a DateTime!!!!!!!!!!
    //fn parsear_instante_utc(valor: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    //    chrono::DateTime::parse_from_rfc3339(valor.trim())
    //        .ok()
    //        .map(|dt| dt.with_timezone(&chrono::Utc))
    //}

    /// Valida los metadatos obligatorios de integridad del evento.
    pub fn validar(&self) -> Result<(), ErrorDominio> {
        if self.id().trim().is_empty() {
            return Err(ErrorDominio::evento_invalido(
                "El id del evento no puede estar vacío.",
            ));
        }

        // Reutiliza exactamente las reglas de validación de DispositivoId
        DispositivoId::nuevo(self.dispositivo_origen())?;

        Ok(())
    }

    /// Compara dos eventos según un orden total determinista:
    /// instante UTC parseado, `dispositivo_origen`, `id` y representación textual de respaldo.
    pub fn comparar_determinista(&self, otro: &Self) -> std::cmp::Ordering {
        self.momento_registro()
            .cmp(&otro.momento_registro())
            .then_with(|| self.dispositivo_origen().cmp(otro.dispositivo_origen()))
            .then_with(|| self.id().cmp(otro.id()))
    }

    /// Ordena un slice mutable de eventos en sitio siguiendo el orden determinista:
    /// `(momento_registro, dispositivo_origen, id)`.
    pub fn ordenar_en_sitio(eventos: &mut [EventoLibro]) {
        eventos.sort_by(Self::comparar_determinista);
    }

    /// Devuelve las referencias a los eventos ordenadas de forma determinista:
    /// `(momento_registro, dispositivo_origen, id)`.
    pub fn ordenar_determinista(eventos: &[EventoLibro]) -> Vec<&EventoLibro> {
        let mut ordenados: Vec<&EventoLibro> = eventos.iter().collect();
        ordenados.sort_by(|a, b| a.comparar_determinista(b));
        ordenados
    }

    /// Compara si dos eventos representan exactamente el mismo hecho de negocio.
    /// En `GastoDeGrupoAplicado` (derivado determinísticamente del servidor),
    /// dos dispositivos pueden registrar distinto `momento_registro` o `dispositivo_origen`
    /// al descargarlo, manteniendo idénticos `id` y `datos`.
    pub fn tiene_mismo_contenido(&self, otro: &Self) -> bool {
        match (self, otro) {
            (
                EventoLibro::GastoDeGrupoAplicado {
                    id: id_a,
                    datos: datos_a,
                    ..
                },
                EventoLibro::GastoDeGrupoAplicado {
                    id: id_b,
                    datos: datos_b,
                    ..
                },
            ) => id_a == id_b && datos_a == datos_b,
            _ => self == otro,
        }
    }

    /// Regla pura de fusión de libros como unión de conjuntos por `id` (INV-13, INV-14):
    /// - Evento nuevo -> se agrega.
    /// - Evento existente con mismo `id` y mismo contenido -> se ignora (idempotencia).
    /// - Evento existente con mismo `id` y contenido distinto -> se rechaza con motivo
    ///   sin modificar el libro ni detener el procesamiento de los demás.
    ///
    /// Los eventos entrantes se ordenan de forma totalmente determinista (desempatando
    /// por contenido serializado ante claves iguales) antes de procesarse.
    pub fn fusionar_con_reporte(
        locales: &[EventoLibro],
        entrantes: &[EventoLibro],
    ) -> ResultadoFusion {
        let mut por_id: std::collections::HashMap<String, EventoLibro> =
            std::collections::HashMap::with_capacity(locales.len() + entrantes.len());

        for evento in Self::ordenar_determinista(locales) {
            por_id
                .entry(evento.id().to_string())
                .or_insert_with(|| evento.clone());
        }

        let mut entrantes_ordenados: Vec<&EventoLibro> = entrantes.iter().collect();
        entrantes_ordenados.sort_by(|a, b| {
            a.comparar_determinista(b).then_with(|| {
                let json_a = serde_json::to_string(a).unwrap_or_default();
                let json_b = serde_json::to_string(b).unwrap_or_default();
                json_a.cmp(&json_b)
            })
        });

        let mut eventos_nuevos = 0usize;
        let mut eventos_existentes = 0usize;
        let mut eventos_rechazados = Vec::new();

        for evento in entrantes_ordenados {
            match por_id.get(evento.id()) {
                None => {
                    por_id.insert(evento.id().to_string(), evento.clone());
                    eventos_nuevos += 1;
                }
                Some(existente) => {
                    if existente.tiene_mismo_contenido(evento) {
                        eventos_existentes += 1;
                    } else {
                        let error = ErrorDominio::evento_repetido_contenido_distinto(evento.id());
                        eventos_rechazados.push(EventoRechazado {
                            id_evento: evento.id().to_string(),
                            motivo: error.mensaje,
                        });
                    }
                }
            }
        }

        let mut eventos_resultantes: Vec<EventoLibro> = por_id.into_values().collect();
        Self::ordenar_en_sitio(&mut eventos_resultantes);

        ResultadoFusion {
            eventos_resultantes,
            eventos_nuevos,
            eventos_existentes,
            eventos_rechazados,
        }
    }

    /// Fusión pura de conjuntos de eventos por `id` que devuelve únicamente los eventos resultantes.
    ///
    /// Aclaraciones:
    /// - Solo es estrictamente conmutativa cuando no existen conflictos (eventos con mismo `id`
    ///   y distinto contenido); ante un conflicto, prevalece el evento del primer conjunto (`locales`).
    /// - Descarta silenciosamente los eventos rechazados sin reportar su motivo.
    ///
    /// Para obtener el conteo de eventos nuevos, existentes y el detalle de rechazos,
    /// utilice [`EventoLibro::fusionar_con_reporte`].
    pub fn fusionar(locales: &[EventoLibro], remotos: &[EventoLibro]) -> Vec<EventoLibro> {
        Self::fusionar_con_reporte(locales, remotos).eventos_resultantes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use chrono::TimeZone;

    fn fecha(anio: i32, mes: u32, dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
    }

    fn instante(
        anio: i32,
        mes: u32,
        dia: u32,
        hora: u32,
        minuto: u32,
        segundo: u32
    ) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(anio, mes, dia, hora, minuto, segundo).single().unwrap()
    }

    #[test]
    fn test_creacion_evento_cuenta_creada() {
        let saldo =
            Monto::nuevo_saldo_inicial(Decimal::new(30000, 2), CodigoMoneda::USD, 2).unwrap();
        let datos = DatosCuentaCreada {
            id_cuenta: "cta-123".to_string(),
            nombre: "Cuenta Ahorro".to_string(),
            tipo: TipoCuenta::Banco,
            moneda: CodigoMoneda::USD,
            saldo_inicial: saldo,
        };

        let evento = EventoLibro::nuevo_cuenta_creada(
            "evt-001",
            instante(2026, 10, 14, 20, 0 ,0),
            "disp-local-pc",
            datos.clone(),
        );

        assert_eq!(evento.id(), "evt-001");
        assert_eq!(evento.tipo(), "cuenta_creada");
        assert_eq!(evento.momento_registro(), &instante(2026, 10, 14, 20, 0 ,0));
        assert_eq!(evento.dispositivo_origen(), "disp-local-pc");
        assert_eq!(evento.id_cuenta(), Some("cta-123"));

        let EventoLibro::CuentaCreada { datos: d, .. } = &evento else {
            panic!("Tipo de evento incorrecto");
        };
        assert_eq!(d, &datos);
    }

    #[test]
    fn test_creacion_evento_movimiento_registrado() {
        let monto = Monto::new(Decimal::new(4550, 2), CodigoMoneda::USD);
        let datos = DatosMovimientoRegistrado {
            id_movimiento: "mov-01".to_string(),
            id_cuenta: "cta-123".to_string(),
            tipo: TipoMovimiento::Gasto,
            monto,
            categoria: None,
            fecha: fecha(2026, 10, 20),
            descripcion: "Almuerzo".to_string(),
        };

        let evento = EventoLibro::nuevo_movimiento_registrado(
            "evt-002",
            instante(2026, 10, 20, 12, 30, 0),
            "disp-01",
            datos.clone(),
        );

        assert_eq!(evento.id(), "evt-002");
        assert_eq!(evento.tipo(), "movimiento_registrado");
        assert_eq!(evento.id_cuenta(), Some("cta-123"));

        let EventoLibro::MovimientoRegistrado { datos: d, .. } = &evento else {
            panic!("Tipo de evento incorrecto");
        };
        assert_eq!(d, &datos);
    }

    #[test]
    fn test_creacion_evento_movimiento_corregido() {
        let monto_ajuste = Monto::new(Decimal::new(45000, 2), CodigoMoneda::USD); // +450.00
        let monto_original = Monto::new(Decimal::new(50000, 2), CodigoMoneda::USD); // 500.00
        let monto_nuevo = Monto::new(Decimal::new(5000, 2), CodigoMoneda::USD); // 50.00

        let datos = DatosMovimientoCorregido {
            id_ajuste: "aj-01".to_string(),
            id_cuenta: "cta-123".to_string(),
            id_movimiento_original: "mov-500".to_string(),
            monto_ajuste,
            monto_original,
            monto_nuevo,
            fecha: fecha(2026, 10, 20),
            descripcion: "Corrección a 50".to_string(),
        };

        let evento = EventoLibro::nuevo_movimiento_corregido(
            "evt-003",
            instante(2026, 10, 20, 13, 0, 0),
            "disp-01",
            datos.clone(),
        );

        assert_eq!(evento.id(), "evt-003");
        assert_eq!(evento.tipo(), "movimiento_corregido");
        assert_eq!(evento.id_cuenta(), Some("cta-123"));

        let EventoLibro::MovimientoCorregido { datos: d, .. } = &evento else {
            panic!("Tipo de evento incorrecto");
        };
        assert_eq!(d, &datos);
    }

    #[test]
    fn test_creacion_evento_categoria_creada() {
        let datos = DatosCategoriaCreada {
            id_categoria: "cursos_online".to_string(),
            nombre: "Cursos Online".to_string(),
            tipo: TipoCategoria::Gasto,
            id_padre: None,
        };

        let evento = EventoLibro::nuevo_categoria_creada(
            "evt-cat-01",
            instante(2026, 10, 24, 12, 0, 0),
            "disp-local",
            datos.clone(),
        );

        assert_eq!(evento.id(), "evt-cat-01");
        assert_eq!(evento.tipo(), "categoria_creada");
        assert_eq!(evento.id_cuenta(), None);

        let EventoLibro::CategoriaCreada { datos: d, .. } = &evento else {
            panic!("Tipo de evento incorrecto");
        };
        assert_eq!(d, &datos);
    }

    #[test]
    fn test_serializacion_deserializacion_evento() {
        let saldo = Monto::cero(CodigoMoneda::VES);
        let datos = DatosCuentaCreada {
            id_cuenta: "cta-ves".to_string(),
            nombre: "Efectivo Bolívares".to_string(),
            tipo: TipoCuenta::Efectivo,
            moneda: CodigoMoneda::VES,
            saldo_inicial: saldo,
        };

        let evento =
            EventoLibro::nuevo_cuenta_creada("evt-999", instante(2026, 10, 24, 21, 0, 0), "disp-01", datos);

        let json = serde_json::to_string(&evento).expect("Debe serializar a JSON");
        assert!(json.contains("\"id\":\"evt-999\""));
        assert!(json.contains("\"tipo\":\"cuenta_creada\""));

        let deserializado: EventoLibro =
            serde_json::from_str(&json).expect("Debe deserializar desde JSON");
        assert_eq!(evento, deserializado);
    }

    #[test]
    fn test_creacion_evento_gasto_de_grupo_aplicado() {
        let monto = Monto::new(
            Decimal::new(3334, 2),
            CodigoMoneda::USD,
        );

        let datos = DatosGastoDeGrupoAplicado {
            id_evento_servidor: "evento-servidor-1".into(),
            id_movimiento: "mov-grupo-1".into(),
            id_cuenta: "cuenta-usd-1".into(),
            grupo_id: "grupo-1".into(),
            nombre_grupo: "Viaje a Mérida".into(),
            gasto_id: "gasto-1".into(),
            concepto: "Hotel".into(),
            monto,
            fecha: instante(2026, 11, 22, 12, 0, 0),
        };

        let evento = EventoLibro::nuevo_gasto_de_grupo_aplicado(
            instante(2026, 11, 22, 13, 0, 0),
            "dispositivo-1",
            datos.clone(),
        ).unwrap();

        assert_eq!(evento.id(), "gasto_grupo:evento-servidor-1");
        assert_eq!(evento.tipo(), "gasto_de_grupo_aplicado");
        assert_eq!(evento.id_cuenta(), Some("cuenta-usd-1"));

        let EventoLibro::GastoDeGrupoAplicado {
            datos: datos_evento,
            ..
        } = &evento else {
            panic!("Tipo de evento incorrecto");
        };

        assert_eq!(datos_evento, &datos);
        assert_eq!(
            datos_evento.id_evento_servidor,
            "evento-servidor-1"
        );
        assert_eq!(datos_evento.monto.cantidad, Decimal::new(3334, 2));
    }

    #[test]
    fn ordenar_determinista_respeta_tupla_momento_dispositivo_id() {
        let cat_a = EventoLibro::nuevo_categoria_creada(
            "evt-b",
            instante(2026, 10, 14, 10, 0, 0),
            "disp-2",
            DatosCategoriaCreada {
                id_categoria: "c1".into(),
                nombre: "Cat 1".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let cat_b = EventoLibro::nuevo_categoria_creada(
            "evt-a",
            instante(2026, 10, 14, 10, 0, 0),
            "disp-2",
            DatosCategoriaCreada {
                id_categoria: "c2".into(),
                nombre: "Cat 2".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let cat_c = EventoLibro::nuevo_categoria_creada(
            "evt-z",
            instante(2026, 10, 14, 10, 0, 0),
            "disp-1",
            DatosCategoriaCreada {
                id_categoria: "c3".into(),
                nombre: "Cat 3".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let cat_d = EventoLibro::nuevo_categoria_creada(
            "evt-0",
            instante(2026, 10, 14, 9, 59, 59),
            "disp-9",
            DatosCategoriaCreada {
                id_categoria: "c4".into(),
                nombre: "Cat 4".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        // Orden esperado:
        // 1. evt-0 (momento más antiguo: 09:59:59Z)
        // 2. evt-z (10:00:00Z, disp-1 < disp-2)
        // 3. evt-a (10:00:00Z, disp-2, id evt-a < evt-b)
        // 4. evt-b (10:00:00Z, disp-2, id evt-b)
        let desordenados = vec![cat_a, cat_b, cat_c, cat_d];
        let ordenados = EventoLibro::ordenar_determinista(&desordenados);
        let ids: Vec<&str> = ordenados.iter().map(|e| e.id()).collect();

        assert_eq!(ids, vec!["evt-0", "evt-z", "evt-a", "evt-b"]);
    }

    #[test]
    fn fusionar_es_idempotente_conmutativo_y_asociativo() {
        let ev1 = EventoLibro::nuevo_categoria_creada(
            "evt-1",
            instante(2026, 10, 14, 10, 0, 0),
            "disp-a",
            DatosCategoriaCreada {
                id_categoria: "c1".into(),
                nombre: "Comida".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let ev2 = EventoLibro::nuevo_categoria_creada(
            "evt-2",
            instante(2026, 10, 14, 10, 0, 0),
            "disp-b",
            DatosCategoriaCreada {
                id_categoria: "c2".into(),
                nombre: "Transporte".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let ev3 = EventoLibro::nuevo_categoria_creada(
            "evt-3",
            instante(2026, 10, 14, 10, 5, 0),
            "disp-a",
            DatosCategoriaCreada {
                id_categoria: "c3".into(),
                nombre: "Salud".into(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let conj_a = vec![ev1.clone(), ev2.clone()];
        let conj_b = vec![ev2.clone(), ev3.clone()];
        let conj_c = vec![ev3, ev1];

        // INV-13: Idempotencia
        let esperado_a: Vec<EventoLibro> = EventoLibro::ordenar_determinista(&conj_a)
            .into_iter()
            .cloned()
            .collect();
        assert_eq!(EventoLibro::fusionar(&conj_a, &conj_a), esperado_a);
        let ab = EventoLibro::fusionar(&conj_a, &conj_b);
        assert_eq!(EventoLibro::fusionar(&ab, &conj_b), ab);

        // INV-14: Conmutatividad (A ∪ B == B ∪ A)
        let ba = EventoLibro::fusionar(&conj_b, &conj_a);
        assert_eq!(ab, ba);

        // Asociatividad ((A ∪ B) ∪ C == A ∪ (B ∪ C))
        let ab_c = EventoLibro::fusionar(&ab, &conj_c);
        let bc = EventoLibro::fusionar(&conj_b, &conj_c);
        let a_bc = EventoLibro::fusionar(&conj_a, &bc);
        assert_eq!(ab_c, a_bc);
    }

    #[test]
    fn fusionar_con_reporte_rechaza_conflicto_sin_detener_los_demas() {
        let ev_local = EventoLibro::nuevo_categoria_creada(
            "evt-1",
            instante(2026, 11, 25, 10, 0, 0),
            "disp-a",
            DatosCategoriaCreada {
                id_categoria: "cat-1".to_string(),
                nombre: "Transporte".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let ev_conflicto = EventoLibro::nuevo_categoria_creada(
            "evt-1",
            instante(2026, 11, 25, 10, 5, 0),
            "disp-b",
            DatosCategoriaCreada {
                id_categoria: "cat-1".to_string(),
                nombre: "Nombre Alterado".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let ev_valido = EventoLibro::nuevo_categoria_creada(
            "evt-2",
            instante(2026, 11, 25, 10, 6, 0),
            "disp-b",
            DatosCategoriaCreada {
                id_categoria: "cat-2".to_string(),
                nombre: "Salud".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let resultado = EventoLibro::fusionar_con_reporte(
            std::slice::from_ref(&ev_local),
            &[ev_local.clone(), ev_conflicto, ev_valido.clone()],
        );

        assert_eq!(resultado.eventos_nuevos, 1);
        assert_eq!(resultado.eventos_existentes, 1);
        assert_eq!(resultado.eventos_rechazados.len(), 1);
        assert_eq!(resultado.eventos_rechazados[0].id_evento, "evt-1");
        assert!(!resultado.eventos_rechazados[0].motivo.contains("INV-"));
        assert_eq!(resultado.eventos_resultantes, vec![ev_local, ev_valido]);
    }

    #[test]
    fn ordenar_determinista_compara_instante_con_decimales_frente_a_exacto() {
        let cat = DatosCategoriaCreada {
            id_categoria: "cat-1".to_string(),
            nombre: "Comida".to_string(),
            tipo: crate::dominio::categoria::TipoCategoria::Gasto,
            id_padre: None,
        };

        let exacto = EventoLibro::nuevo_categoria_creada(
            "evt-1",
            instante(2026, 11, 25, 10, 0, 0),
            "disp-a",
            cat.clone(),
        );
        let con_decimales = EventoLibro::nuevo_categoria_creada(
            "evt-2",
            instante(2026, 11, 25, 10, 0, 0),
            "disp-a",
            cat.clone(),
        );
        let siguiente = EventoLibro::nuevo_categoria_creada(
            "evt-3",
            instante(2026, 11, 25, 10, 0, 1),
            "disp-a",
            cat,
        );

        let desordenados = [
            siguiente.clone(),
            con_decimales.clone(),
            exacto.clone(),
        ];
        let ordenados = EventoLibro::ordenar_determinista(&desordenados);

        assert_eq!(ordenados, vec![&exacto, &con_decimales, &siguiente]);
    }

    #[test]
    fn fusionar_entrantes_conflictivos_da_mismo_resultado_en_cualquier_orden() {
        let ev_a = EventoLibro::nuevo_categoria_creada(
            "evt-conflicto",
            instante(2026, 11, 25, 10, 0, 0),
            "disp-a",
            DatosCategoriaCreada {
                id_categoria: "cat-1".to_string(),
                nombre: "Opcion A".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let ev_b = EventoLibro::nuevo_categoria_creada(
            "evt-conflicto",
            instante(2026, 11, 25, 10, 0, 0),
            "disp-a",
            DatosCategoriaCreada {
                id_categoria: "cat-1".to_string(),
                nombre: "Opcion B".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let res_ab = EventoLibro::fusionar_con_reporte(&[], &[ev_a.clone(), ev_b.clone()]);
        let res_ba = EventoLibro::fusionar_con_reporte(&[], &[ev_b, ev_a]);

        assert_eq!(res_ab, res_ba);
        assert_eq!(res_ab.eventos_nuevos, 1);
        assert_eq!(res_ab.eventos_rechazados.len(), 1);
    }

    #[test]
    fn fusionar_nunca_pierde_ni_modifica_eventos_locales_ante_rechazos() {
        let local_1 = EventoLibro::nuevo_categoria_creada(
            "evt-1",
            instante(2026, 11, 25, 10, 0, 0),
            "disp-local",
            DatosCategoriaCreada {
                id_categoria: "cat-1".to_string(),
                nombre: "Original Local".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let local_2 = EventoLibro::nuevo_categoria_creada(
            "evt-2",
            instante(2026, 11, 25, 10, 1, 0),
            "disp-local",
            DatosCategoriaCreada {
                id_categoria: "cat-2".to_string(),
                nombre: "Hogar".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );
        let remoto_alterado = EventoLibro::nuevo_categoria_creada(
            "evt-1",
            instante(2026, 11, 25, 10, 5, 0),
            "disp-remoto",
            DatosCategoriaCreada {
                id_categoria: "cat-1".to_string(),
                nombre: "Alterado Remoto".to_string(),
                tipo: crate::dominio::categoria::TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let locales = vec![local_1.clone(), local_2.clone()];
        let resultado = EventoLibro::fusionar_con_reporte(&locales, &[remoto_alterado]);

        assert_eq!(resultado.eventos_rechazados.len(), 1);
        assert_eq!(resultado.eventos_resultantes, locales);
    }

    #[test]
    fn misma_parte_de_grupo_bajada_por_dos_dispositivos_se_fusiona_sin_rechazos() {
        let id_servidor = "srv-evt-77";
        let id_mov = EventoLibro::id_movimiento_gasto_grupo(id_servidor);
        let monto = Monto::new(Decimal::new(2500, 2), CodigoMoneda::USD);

        let construir_datos = || DatosGastoDeGrupoAplicado {
            id_evento_servidor: id_servidor.to_string(),
            id_movimiento: id_mov.clone(),
            id_cuenta: "cta-compartida".to_string(),
            grupo_id: "grp-1".to_string(),
            nombre_grupo: "Viaje".to_string(),
            gasto_id: "gst-1".to_string(),
            concepto: "Cena".to_string(),
            monto: monto.clone(),
            fecha: instante(2026, 11, 25, 12, 0, 0),
        };

        let ev_disp_a = EventoLibro::nuevo_gasto_de_grupo_aplicado(
            instante(2026, 11, 25, 10, 0, 0),
            "disp-a",
            construir_datos(),
        )
        .unwrap();
        let ev_disp_b = EventoLibro::nuevo_gasto_de_grupo_aplicado(
            instante(2026, 11, 25, 10, 2, 15),
            "disp-b",
            construir_datos(),
        )
        .unwrap();

        let resultado = EventoLibro::fusionar_con_reporte(&[ev_disp_a.clone()], &[ev_disp_b]);

        assert_eq!(resultado.eventos_nuevos, 0);
        assert_eq!(resultado.eventos_existentes, 1);
        assert!(resultado.eventos_rechazados.is_empty());
        assert_eq!(resultado.eventos_resultantes, vec![ev_disp_a]);
    }

}
