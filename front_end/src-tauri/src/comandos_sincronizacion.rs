use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use uuid::Uuid;

use crate::aplicacion::exportar_libro::{exportar_libro, EntradaExportarLibro, ErrorExportarLibro};
use crate::aplicacion::importar_copia::{importar_copia, ErrorImportarCopia};
use crate::aplicacion::puertos::sincronizacion::{
    AlmacenSecretosSincronizacion, CredencialesGit, ErrorAlmacenSecretos, TransporteSincronizacion,
};
use crate::aplicacion::sincronizar_libro::{sincronizar_libro, ErrorSincronizarLibro};
use crate::dominio::errores::validar_frase_paso;
use crate::dominio::evento::{EventoRechazado, InformeSincronizacion, ResultadoFusion};
use crate::infraestructura::almacen_secretos_keyring::AlmacenSecretosKeyring;
use crate::infraestructura::cifrador_libro::CifradorArgon2XChaCha20;
use crate::infraestructura::serializador_libro::SerializadorTextoLibro;
use crate::infraestructura::sistema::{GeneradorIdUuid, RelojSistema};
use crate::infraestructura::sqlite_repo::{
    DestinoSincronizacion, RepositorioLibroSqlite, TipoDestinoSincronizacion,
};
use crate::infraestructura::gestor_libros::EstadoLibros;
use crate::infraestructura::transporte_carpeta::TransporteCarpeta;
use crate::infraestructura::transporte_git::TransporteGit;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoImportacionDto {
    pub eventos_nuevos: usize,
    pub eventos_existentes: usize,
    pub eventos_rechazados: Vec<EventoRechazado>,
}

impl From<ResultadoFusion> for ResultadoImportacionDto {
    fn from(resultado: ResultadoFusion) -> Self {
        Self {
            eventos_nuevos: resultado.eventos_nuevos,
            eventos_existentes: resultado.eventos_existentes,
            eventos_rechazados: resultado.eventos_rechazados,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoExportacionDto {
    pub cantidad_eventos: usize,
    pub cifrada: bool,
}

#[tauri::command]
pub async fn exportar_copia_seguridad(
    app: AppHandle,
    ruta: String,
    frase_paso: Option<String>,
    confirmacion_frase_paso: Option<String>,
    generacion_libro: u64,
) -> Result<ResultadoExportacionDto, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Mutex<EstadoLibros>>();
        let estado = state
            .lock()
            .map_err(|_| "No se pudo acceder al gestor de libros.".to_string())?;

        estado.verificar_generacion(generacion_libro)?;

        let repositorio = estado.repositorio()?;

        let salida = exportar_libro(
            repositorio,
            &RelojSistema,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            EntradaExportarLibro {
                frase_paso,
                confirmacion_frase_paso,
            },
        )
        .map_err(error_exportacion)?;

        escribir_archivo_atomico(Path::new(&ruta), &salida.contenido)?;
        Ok(ResultadoExportacionDto {
            cantidad_eventos: salida.cantidad_eventos,
            cifrada: salida.cifrada,
        })
    })
    .await
    .map_err(|e| format!("Error ejecutando la tarea de exportación: {e}"))?
}

#[tauri::command]
pub async fn importar_copia_seguridad(
    app: AppHandle,
    ruta: String,
    frase_paso: Option<String>,
    generacion_libro: u64,
) -> Result<ResultadoImportacionDto, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let contenido = fs::read(&ruta)
            .map_err(|_| "No se pudo leer el archivo de copia de seguridad.".to_string())?;
        let state = app.state::<Mutex<EstadoLibros>>();
        let mut estado = state
            .lock()
            .map_err(|_| "No se pudo acceder al gestor de libros.".to_string())?;

        estado.verificar_generacion(generacion_libro)?;

        let repositorio = estado.repositorio_mut()?;

        let resultado = importar_copia(
            repositorio,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            &contenido,
            frase_paso.as_deref(),
        )
        .map_err(error_importacion)?;
        Ok(resultado.into())
    })
    .await
    .map_err(|e| format!("Error ejecutando la tarea de importación: {e}"))?
}

#[tauri::command]
pub fn obtener_configuracion_sincronizacion(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<crate::infraestructura::sqlite_repo::EstadoSincronizacionPersonal, String> {
    let estado = repositorio
        .lock()
        .map_err(|_| "No se pudo acceder al libro local.".to_string())?;

    estado.verificar_generacion(generacion_libro)?;

    let repositorio = estado.repositorio()?;

    repositorio
        .estado_sincronizacion_personal()
        .map_err(|_| "No se pudo leer la configuración de sincronización.".to_string())
}

#[tauri::command]
pub fn configurar_destino_sincronizacion(
    tipo: Option<String>,
    ubicacion: Option<String>,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<(), String> {
    let destino = match (tipo, ubicacion) {
        (None, None) => None,
        (Some(tipo), Some(ubicacion)) => {
            if ubicacion.trim().is_empty() || ubicacion.chars().any(char::is_control) {
                return Err("La ubicación del destino no es válida.".to_string());
            }
            let tipo = match tipo.as_str() {
                "carpeta" => {
                    if !Path::new(&ubicacion).is_dir() {
                        return Err(
                            "La carpeta de sincronización no existe o no es accesible.".to_string()
                        );
                    }
                    TipoDestinoSincronizacion::Carpeta
                }
                "git" => {
                    if !remoto_git_valido(&ubicacion) {
                        return Err(
                            "Usa una dirección Git SSH de GitHub válida o una URL HTTPS sin credenciales."
                                .to_string(),
                        );
                    }
                    TipoDestinoSincronizacion::Git
                }
                _ => return Err("El tipo de destino debe ser 'carpeta' o 'git'.".to_string()),
            };
            Some(DestinoSincronizacion { tipo, ubicacion })
        }
        _ => return Err("Tipo y ubicación deben configurarse o borrarse juntos.".to_string()),
    };

    let mut estado = repositorio
        .lock()
        .map_err(|_| "No se pudo acceder al libro local.".to_string())?;

    estado.verificar_generacion(generacion_libro)?;

    let repositorio = estado.repositorio_mut()?;

    repositorio
        .configurar_destino_sincronizacion(destino.as_ref())
        .map_err(|_| "No se pudo guardar la configuración de sincronización.".to_string())
}

#[tauri::command]
pub fn guardar_frase_paso_sincronizacion(
    frase_paso: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<(), String> {
    validar_frase_paso(&frase_paso)
        .map_err(|_| "La frase de paso debe tener al menos 12 caracteres.".to_string())?;

    let estado = repositorio
        .lock()
        .map_err(|_| "No se pudo acceder al gestor de libros.".to_string())?;

    estado.verificar_generacion(generacion_libro)?;

    estado.repositorio()?;

    let perfil = estado.perfil_activo().unwrap_or("local");

    let mut secretos = AlmacenSecretosKeyring::para_perfil(perfil)?;

    secretos
        .guardar_frase_paso(&frase_paso)
        .map_err(error_almacen_secretos)
}

#[tauri::command]
pub fn actualizar_credenciales_git(
    usuario: String,
    token: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<(), String> {
    if usuario.trim().is_empty() || token.trim().is_empty() {
        return Err("El usuario y el token de Git son obligatorios.".to_string());
    }

    let estado = repositorio
        .lock()
        .map_err(|_| "No se pudo acceder al gestor de libros.".to_string())?;

    estado.verificar_generacion(generacion_libro)?;

    estado.repositorio()?;

    let perfil = estado.perfil_activo().unwrap_or("local");

    let mut secretos = AlmacenSecretosKeyring::para_perfil(perfil)?;
    secretos
        .guardar_credenciales_git(&CredencialesGit { usuario, token })
        .map_err(error_almacen_secretos)
}

#[tauri::command]
pub async fn sincronizar_libro_personal(
    app: AppHandle,
    generacion_libro: u64,
) -> Result<InformeSincronizacion, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Mutex<EstadoLibros>>();
        let mut gestor = state
            .lock()
            .map_err(|_| "No se pudo acceder al gestor de libros.".to_string())?;

        gestor.verificar_generacion(generacion_libro)?;

        let perfil = gestor.perfil_activo().unwrap_or("local").to_string();
        let repositorio = gestor.repositorio_mut()?;
        let estado = repositorio
            .estado_sincronizacion_personal()
            .map_err(|_| "No se pudo leer la configuración de sincronización.".to_string())?;
        let destino = estado
            .destino
            .ok_or_else(|| "Configura primero un destino de sincronización.".to_string())?;
        let secretos = AlmacenSecretosKeyring::para_perfil(&perfil)?;

        let resultado = match destino.tipo {
            TipoDestinoSincronizacion::Carpeta => {
                let mut transporte = TransporteCarpeta::nuevo(PathBuf::from(destino.ubicacion));
                ejecutar_sincronizacion(
                    repositorio,
                    &mut transporte,
                    &secretos,
                    &estado.dispositivo_id,
                )
            }
            TipoDestinoSincronizacion::Git => {
                let credenciales = secretos
                    .obtener_credenciales_git()
                    .map_err(error_almacen_secretos)?;
                let directorio_app = app.path().app_data_dir().map_err(|_| {
                    "No se pudo acceder al almacenamiento local de la aplicación.".to_string()
                })?;
                let mut transporte = TransporteGit::nuevo(
                    destino.ubicacion,
                    directorio_app.join("sincronizacion_git").join(&perfil),
                    credenciales,
                );
                ejecutar_sincronizacion(
                    repositorio,
                    &mut transporte,
                    &secretos,
                    &estado.dispositivo_id,
                )
            }
        };
        resultado.map_err(error_sincronizacion)
    })
    .await
    .map_err(|e| format!("Error ejecutando la tarea de sincronización: {e}"))?
}

fn ejecutar_sincronizacion(
    repositorio: &mut RepositorioLibroSqlite,
    transporte: &mut dyn TransporteSincronizacion,
    secretos: &dyn AlmacenSecretosSincronizacion,
    dispositivo_id: &str,
) -> Result<InformeSincronizacion, ErrorSincronizarLibro> {
    sincronizar_libro(
        repositorio,
        transporte,
        &SerializadorTextoLibro,
        &CifradorArgon2XChaCha20,
        secretos,
        &RelojSistema,
        &mut GeneradorIdUuid,
        dispositivo_id,
    )
}

fn remoto_git_valido(remoto: &str) -> bool {
    if remoto.trim() != remoto || remoto.chars().any(char::is_control) {
        return false;
    }

    // Acepta URLs SSH de Git con formato usuario@host:ruta
    if let Some((usuario_host, ruta)) = remoto.split_once(':') {
        if let Some((usuario, host)) = usuario_host.split_once('@') {
            let identificador_valido = |s: &str| {
                !s.is_empty() && s.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
                })
            };

            return identificador_valido(usuario)
                && identificador_valido(host)
                && !ruta.is_empty()
                && !ruta.starts_with('-')
                && ruta.split('/').all(|parte| {
                    !parte.is_empty()
                        && parte != "."
                        && parte != ".."
                        && !parte.starts_with('-')
                        && parte.bytes().all(|b| {
                            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')
                        })
                });
        }
    }

    // Repositorios locales utilizados como remotos.
    if remoto.starts_with("file://") {
        return remoto.len() > "file://".len();
    }

    // Repositorios HTTPS sin credenciales incrustadas.
    if !remoto.starts_with("https://") {
        return false;
    }

    let autoridad = remoto
        .split_once("://")
        .map(|(_, resto)| resto.split('/').next().unwrap_or_default())
        .unwrap_or_default();

    !autoridad.is_empty() && !autoridad.contains('@') && !remoto.contains('?') && !remoto.contains('#')
}

fn escribir_archivo_atomico(ruta: &Path, contenido: &[u8]) -> Result<(), String> {
    if ruta.as_os_str().is_empty() {
        return Err("Selecciona una ruta para guardar la copia.".to_string());
    }
    let directorio = ruta
        .parent()
        .filter(|padre| !padre.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let nombre = ruta
        .file_name()
        .ok_or_else(|| "La ruta de la copia no es válida.".to_string())?;
    let temporal = directorio.join(format!(
        ".{}.{}.tmp",
        nombre.to_string_lossy(),
        Uuid::new_v4()
    ));
    let resultado = (|| {
        let mut archivo = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporal)
            .map_err(|_| "No se pudo crear el archivo de copia.".to_string())?;
        archivo
            .write_all(contenido)
            .and_then(|_| archivo.sync_all())
            .map_err(|_| "No se pudo escribir el archivo de copia.".to_string())?;
        fs::rename(&temporal, ruta)
            .map_err(|_| "No se pudo finalizar el archivo de copia.".to_string())
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(temporal);
    }
    resultado
}

fn error_exportacion(error: ErrorExportarLibro) -> String {
    let mensaje = error.to_string();
    match error {
        ErrorExportarLibro::FrasePasoInvalida
        | ErrorExportarLibro::FrasesPasoNoCoinciden
        | ErrorExportarLibro::ConfirmacionIncompleta
        | ErrorExportarLibro::Formato => mensaje,
        ErrorExportarLibro::Cifrado => "No se pudo cifrar la copia de seguridad.".to_string(),
        ErrorExportarLibro::Repositorio(_) => "No se pudo leer el libro local.".to_string(),
    }
}

fn error_importacion(error: ErrorImportarCopia) -> String {
    let mensaje = error.to_string();
    match error {
        ErrorImportarCopia::VersionNoSoportada(_)
        | ErrorImportarCopia::ArchivoMalformado
        | ErrorImportarCopia::FrasePasoInvalida
        | ErrorImportarCopia::FrasePasoRequerida
        | ErrorImportarCopia::FraseIncorrectaODatosDanados => mensaje,
        ErrorImportarCopia::ErrorCifrado => {
            "No se pudo descifrar la copia de seguridad.".to_string()
        }
        ErrorImportarCopia::Repositorio(_) => "No se pudo actualizar el libro local.".to_string(),
    }
}

fn error_sincronizacion(error: ErrorSincronizarLibro) -> String {
    match error {
        ErrorSincronizarLibro::Repositorio(_) => {
            "No se pudo actualizar el libro local.".to_string()
        }
        ErrorSincronizarLibro::AlmacenSecretos => {
            "No se pudo acceder al almacén de secretos del sistema.".to_string()
        }
        otro => otro.to_string(),
    }
}

fn error_almacen_secretos(_: ErrorAlmacenSecretos) -> String {
    "No se pudo acceder al almacén de secretos del sistema.".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_acepta_credenciales_incrustadas_en_la_url_git() {
        assert!(remoto_git_valido("https://git.example.org/grupo/libro.git"));
        assert!(!remoto_git_valido(
            "https://usuario:secreto@git.example.org/grupo/libro.git"
        ));
        assert!(!remoto_git_valido(
            "https://git.example.org/grupo/libro.git?token=secreto"
        ));
        assert!(!remoto_git_valido("http://git.example.org/grupo/libro.git"));
    }

    #[test]
    fn importar_copia_con_cifrado_o_archivo_invalido_devuelve_error_sin_panico() {
        let mut repo = RepositorioLibroSqlite::abrir(":memory:").unwrap();
        let salida = exportar_libro(
            &repo,
            &RelojSistema,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            EntradaExportarLibro {
                frase_paso: Some("clave-correcta-2026".to_string()),
                confirmacion_frase_paso: Some("clave-correcta-2026".to_string()),
            },
        )
        .unwrap();

        let err_frase = importar_copia(
            &mut repo,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            &salida.contenido,
            Some("clave-equivocada-2026"),
        )
        .unwrap_err();
        assert_eq!(
            error_importacion(err_frase),
            "Frase de paso incorrecta o archivo dañado."
        );

        let mut corrupto = salida.contenido.clone();
        corrupto[18] = 0xFF;
        let err_corrupto = importar_copia(
            &mut repo,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            &corrupto,
            Some("clave-correcta-2026"),
        )
        .unwrap_err();
        assert_eq!(
            error_importacion(err_corrupto),
            "Frase de paso incorrecta o archivo dañado."
        );

        let err_binario = importar_copia(
            &mut repo,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            &[0xFF, 0x00, 0xFE, 0x01],
            Some("clave-correcta-2026"),
        )
        .unwrap_err();
        assert_eq!(
            error_importacion(err_binario),
            "El archivo de copia de seguridad está mal formado."
        );
    }

    #[test]
    fn exportacion_importacion_conserva_eventos_entrega9() {
        use crate::aplicacion::puertos::RepositorioLibro;
        use crate::dominio::categoria::TipoCategoria;
        use crate::dominio::evento::{
            DatosCategoriaCreada, DatosPresupuestoDefinido, EventoLibro,
        };
        use crate::dominio::moneda::CodigoMoneda;
        use crate::dominio::monto::Monto;
        use chrono::{NaiveDate, TimeZone, Utc};
        use rust_decimal::Decimal;

        let momento = Utc
            .with_ymd_and_hms(2026, 11, 1, 12, 0, 0)
            .single()
            .unwrap();

        let categoria = EventoLibro::nuevo_categoria_creada(
            "evento-categoria-e9",
            momento,
            "prueba",
            DatosCategoriaCreada {
                id_categoria: "categoria-e9".into(),
                nombre: "Alimentación E9".into(),
                tipo: TipoCategoria::Gasto,
                id_padre: None,
            },
        );

        let presupuesto = EventoLibro::nuevo_presupuesto_definido(
            "evento-presupuesto-e9",
            momento,
            "prueba",
            DatosPresupuestoDefinido {
                id_categoria: "categoria-e9".into(),
                monto_limite: Monto::new(
                    Decimal::new(6000000, 2),
                    CodigoMoneda::VES,
                ),
                umbral_porcentaje: 80,
                mes_inicio: NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
            },
        );

        let eventos = vec![categoria, presupuesto];

        let mut origen = RepositorioLibroSqlite::abrir(":memory:").unwrap();
        let mut destino = RepositorioLibroSqlite::abrir(":memory:").unwrap();

        for evento in &eventos {
            origen.guardar(evento.clone()).unwrap();
        }

        let copia = exportar_libro(
            &origen,
            &RelojSistema,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            EntradaExportarLibro::default(),
        )
        .unwrap();

        assert_eq!(copia.cantidad_eventos, 2);

        let resultado = importar_copia(
            &mut destino,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            &copia.contenido,
            None,
        )
        .unwrap();

        assert_eq!(resultado.eventos_nuevos, 2);
        assert_eq!(destino.listar_eventos().unwrap(), eventos);

        // Reimportar no debe duplicar eventos.
        let segunda_importacion = importar_copia(
            &mut destino,
            &SerializadorTextoLibro,
            &CifradorArgon2XChaCha20,
            &copia.contenido,
            None,
        )
        .unwrap();

        assert_eq!(segunda_importacion.eventos_nuevos, 0);
        assert_eq!(segunda_importacion.eventos_existentes, 2);
        assert_eq!(destino.listar_eventos().unwrap().len(), 2);
    }
}
