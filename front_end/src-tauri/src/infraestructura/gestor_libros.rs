use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;

use crate::infraestructura::sqlite_repo::RepositorioLibroSqlite;

const NOMBRE_LIBRO_LOCAL: &str = "cuentas_claras_libro.db";
const CARPETA_LIBROS: &str = "libros_usuarios";
const ARCHIVO_METADATOS: &str = "perfil_activo.json";

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MetadatosPerfil {
    pub libro_local_reclamado_por: Option<String>,
    pub reclamo_en_curso: Option<String>,
    pub ultimo_usuario_autenticado: Option<String>,
}

pub struct EstadoLibros {
    directorio_datos: PathBuf,
    perfil_activo: Option<String>,
    repositorio: Option<RepositorioLibroSqlite>,
    generacion: u64,
    sesion_verificada: bool,
}

impl EstadoLibros {
    pub fn nuevo(directorio_datos: PathBuf) -> Result<Self, String> {
        let ruta = resolver_ruta_para_usuario(&directorio_datos, None)?;

        let repositorio = RepositorioLibroSqlite::abrir(&ruta)
            .map_err(|e| e.0)?;

        Ok(Self {
            directorio_datos,
            perfil_activo: None,
            repositorio: Some(repositorio),
            generacion: 0,
            sesion_verificada: false,
        })
    }

    pub fn nuevo_con_sesion_pendiente(
        directorio_datos: PathBuf,
    ) -> Self {
        Self {
            directorio_datos,
            perfil_activo: None,
            repositorio: None,
            generacion: 0,
            sesion_verificada: false,
        }
    }

    pub fn repositorio(&self) -> Result<&RepositorioLibroSqlite, String> {
        self.repositorio
            .as_ref()
            .ok_or_else(|| "No hay un libro activo disponible.".to_string())
    }

    pub fn repositorio_mut(&mut self) -> Result<&mut RepositorioLibroSqlite, String> {
        self.repositorio
            .as_mut()
            .ok_or_else(|| "No hay un libro activo disponible.".to_string())
    }

    pub fn perfil_activo(&self) -> Option<&str> {
        self.perfil_activo.as_deref()
    }

    pub fn cambiar_perfil(&mut self, usuario_id: Option<&str>) -> Result<(), String> {
        // Si ya estamos utilizando ese perfil, no hacemos nada.
        if self.perfil_activo.as_deref() == usuario_id && self.repositorio.is_some() {
            return Ok(());
        }

        // Validar el ID antes de cerrar la conexión.
        if let Some(id) = usuario_id {
            sanitizar_usuario_id(id)?;
        }

        // Aumenta en 1 el contador de generaciones
        self.generacion = self.generacion
            .checked_add(1)
            .ok_or("Se agotó el contador de generaciones de perfil.")?;

        // Retirar y cerrar el repositorio anterior.
        let repositorio_anterior = self.repositorio.take();
        drop(repositorio_anterior);

        // Resolver el nuevo libro. Esto puede reclamar el libro local.
        let ruta = resolver_ruta_para_usuario(
            &self.directorio_datos,
            usuario_id,
        )?;

        // Abrir el repositorio correspondiente al nuevo perfil.
        let repositorio = RepositorioLibroSqlite::abrir(&ruta)
            .map_err(|e| e.0)?;

        self.repositorio = Some(repositorio);
        self.perfil_activo = usuario_id.map(str::to_string);

        Ok(())
    }

    pub fn generacion(&self) -> u64 {
        self.generacion
    }

    pub fn verificar_generacion(
        &self,
        esperada: u64,
    ) -> Result<(), String> {
        if self.generacion != esperada {
            return Err(
                "La sesión cambió durante la operación. Se descartaron sus resultados locales"
                    .to_string(),
            );
        }

        Ok(())
    }

    pub fn sesion_verificada(&self) -> bool {
        self.sesion_verificada
    }

    pub fn marcar_sesion_verificada(&mut self, verificada: bool) {
        self.sesion_verificada = verificada;
    }

    pub fn guardar_ultimo_usuario_autenticado(
        &self,
        usuario_id: Option<&str>,
    ) -> Result<(), String> {
        let mut metadatos = leer_metadatos_perfil(&self.directorio_datos)?;
        metadatos.ultimo_usuario_autenticado = usuario_id.map(str::to_string);
        guardar_metadatos_perfil(&self.directorio_datos, &metadatos)
    }

    /// Si no se pudo validar el token en línea al arrancar, abre el último libro
    /// verificado (o el libro local invitado si no existe registro previo) para que
    /// las funciones personales e informes sigan operando sin bloqueo offline.
    pub fn abrir_respaldo_offline(&mut self) -> Result<(), String> {
        if self.repositorio.is_some() {
            return Ok(());
        }

        let usuario_recordado = leer_metadatos_perfil(&self.directorio_datos)
            .ok()
            .and_then(|m| m.ultimo_usuario_autenticado)
            .and_then(|id| sanitizar_usuario_id(&id).ok());

        self.sesion_verificada = false;
        self.cambiar_perfil(usuario_recordado.as_deref())
    }

    pub fn contexto_libro(&self) -> Result<ContextoLibro, String> {
        self.repositorio()?;

        Ok(ContextoLibro {
            generacion: self.generacion,
            usuario_id: self.perfil_activo.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextoLibro {
    pub generacion: u64,
    pub usuario_id: Option<String>,
}

pub struct CoordinadorSesion {
    pub bloqueo: tokio::sync::RwLock<()>,
}

impl Default for CoordinadorSesion {
    fn default() -> Self {
        Self {
            bloqueo: tokio::sync::RwLock::new(()),
        }
    }
}

/// Comprueba que un identificador de usuario sea seguro para usarlo
/// como parte del nombre de un archivo.
pub fn sanitizar_usuario_id(usuario_id: &str) -> Result<String, String> {
    if usuario_id.is_empty() {
        return Err("El identificador del usuario no puede estar vacío.".into());
    }

    if !usuario_id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(
            "El identificador del usuario contiene caracteres no permitidos.".into()
        );
    }

    Ok(usuario_id.to_string())
}

/// Ruta del libro local utilizado sin sesión.
pub fn ruta_libro_local(dir_datos: &Path) -> PathBuf {
    dir_datos.join(NOMBRE_LIBRO_LOCAL)
}

/// Ruta del libro personal de un usuario.
pub fn ruta_libro_usuario(
    dir_datos: &Path,
    usuario_id: &str,
) -> Result<PathBuf, String> {
    let id = sanitizar_usuario_id(usuario_id)?;

    Ok(dir_datos
        .join(CARPETA_LIBROS)
        .join(format!("libro_{id}.db")))
}

pub fn leer_metadatos_perfil(
    dir_datos: &Path,
) -> Result<MetadatosPerfil, String> {
    let ruta = dir_datos.join(ARCHIVO_METADATOS);

    if !ruta.exists() {
        return Ok(MetadatosPerfil::default());
    }

    let contenido = fs::read_to_string(&ruta)
        .map_err(|e| format!("Error leyendo metadatos: {e}"))?;

    serde_json::from_str(&contenido)
        .map_err(|e| format!("Metadatos de perfil inválidos: {e}"))
}

pub fn guardar_metadatos_perfil(
    dir_datos: &Path,
    metadatos: &MetadatosPerfil,
) -> Result<(), String> {
    fs::create_dir_all(dir_datos)
        .map_err(|e| format!("Error creando directorio: {e}"))?;

    let destino = dir_datos.join(ARCHIVO_METADATOS);
    let temporal = dir_datos.join(format!(
        ".perfil_activo_{}.tmp",
        uuid::Uuid::new_v4()
    ));

    let contenido = serde_json::to_vec_pretty(metadatos)
        .map_err(|e| format!("Error serializando metadatos: {e}"))?;

    let resultado = (|| -> Result<(), String> {
        let mut archivo = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporal)
            .map_err(|e| format!("Error creando temporal: {e}"))?;

        archivo.write_all(&contenido)
            .map_err(|e| format!("Error escribiendo metadatos: {e}"))?;

        archivo.sync_all()
            .map_err(|e| format!("Error sincronizando metadatos: {e}"))?;

        drop(archivo);

        fs::rename(&temporal, &destino)
            .map_err(|e| format!("Error reemplazando metadatos: {e}"))?;

        Ok(())
    })();

    if resultado.is_err() {
        let _ = fs::remove_file(&temporal);
    }

    resultado
}

// Asegura que una base de datos SQLite pueda moverse sin perder información
fn preparar_libro_para_traslado(ruta: &Path) -> Result<(), String> {
    // Si el archivo no existe, no hay nada que preparar
    if !ruta.exists() {
        return Ok(());
    }

    // Abre una conexión temporal. Es necesario que la conexión principal esté cerrada
    let conexion = rusqlite::Connection::open(ruta)
        .map_err(|e| format!("Error abriendo libro para traslado: {e}"))?;

    let ocupado: i64 = conexion
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |fila| {
            fila.get(0)
        })
        .map_err(|e| format!("Error consolidando WAL: {e}"))?;

    if ocupado != 0 {
        return Err(
            "SQLite todavía tiene conexiones que impiden el traslado.".into()
        );
    }

    conexion.close()
        .map_err(|(_, e)| format!("Error cerrando SQLite: {e}"))?;

    // El traslado exige acceso exclusivo al libro.
    // Los auxiliares ya no deben contener cambios sin consolidar.
    for sufijo in ["-wal", "-shm"] {
        let auxiliar = PathBuf::from(format!("{}{sufijo}", ruta.display()));

        if auxiliar.exists() {
            return Err(format!(
                "El archivo auxiliar {} todavía existe. \
                No se puede trasladar el libro con seguridad.",
                auxiliar.display()
            ));
        }
    }

    Ok(())
}

fn recuperar_reclamo_pendiente(
    dir_datos: &Path,
    metadatos: &mut MetadatosPerfil,
) -> Result<(), String> {
    let Some(usuario_id) = metadatos.reclamo_en_curso.clone() else {
        return Ok(());
    };

    let ruta_local = ruta_libro_local(dir_datos);
    let ruta_usuario = ruta_libro_usuario(dir_datos, &usuario_id)?;

    match (ruta_local.exists(), ruta_usuario.exists()) {
        // El libro todavía no fue trasladado.
        (true, false) => {
            fs::create_dir_all(
                ruta_usuario.parent().ok_or("Ruta inválida")?
            )
            .map_err(|e| format!("Error creando directorio: {e}"))?;

            preparar_libro_para_traslado(&ruta_local)?;

            fs::rename(&ruta_local, &ruta_usuario)
                .map_err(|e| format!("Error recuperando reclamo: {e}"))?;
        }

        // El traslado terminó, pero faltó actualizar los metadatos.
        (false, true) => {}

        // Estado ambiguo: no debemos sobrescribir ningún libro.
        (true, true) => {
            return Err(
                "Existen ambos libros durante un reclamo pendiente.".into()
            );
        }

        // No podemos determinar dónde quedó el libro.
        (false, false) => {
            return Err(
                "No se encontró el libro de un reclamo pendiente.".into()
            );
        }
    }

    metadatos.libro_local_reclamado_por = Some(usuario_id);
    metadatos.reclamo_en_curso = None;

    guardar_metadatos_perfil(dir_datos, metadatos)
}

// Determina qué archivo SQLite corresponde a un usuario, y si es necesario reclama
// el libro local existente
pub fn resolver_ruta_para_usuario(
    dir_datos: &Path,
    usuario_id: Option<&str>,
) -> Result<PathBuf, String> {
    // Si el directorio donde se almacenarán los libros no existe, lo crea
    fs::create_dir_all(dir_datos)
        .map_err(|e| format!("Error creando directorio de datos: {e}"))?;

    let mut metadatos = leer_metadatos_perfil(dir_datos)?;

    // Recupera reclamos pendientes ANTES de sleccionar el perfil, incluso estando en
    // modo invitado
    recuperar_reclamo_pendiente(dir_datos, &mut metadatos)?;

    // Verifica si hay un usuario autenticado. Si no, retorna directamente cuentas_claras_libro.db
    let Some(usuario_id) = usuario_id else {
        return Ok(ruta_libro_local(dir_datos));
    };

    let id = sanitizar_usuario_id(usuario_id)?;
    let ruta_usuario = ruta_libro_usuario(dir_datos, &id)?;
    let ruta_local = ruta_libro_local(dir_datos);

    fs::create_dir_all(
        ruta_usuario.parent().ok_or("Ruta de usuario inválida")?
    )
    .map_err(|e| format!("Error creando carpeta de usuarios: {e}"))?;

    // Si alguien ya reclamó el libro local,
    // o el usuario ya tiene uno propio, no trasladamos nada.
    if metadatos.libro_local_reclamado_por.is_some() || ruta_usuario.exists() {
        return Ok(ruta_usuario);
    }

    // Si no existe libro local, no hay archivo que trasladar
    if !ruta_local.exists() {
        metadatos.libro_local_reclamado_por = Some(id);
        guardar_metadatos_perfil(dir_datos, &metadatos)?;

        //RepositorioLibroSqlite::abrir() creará el libro
        return Ok(ruta_usuario);
    }

    // Existe un libro local: registrar el reclamo pendiente
    metadatos.reclamo_en_curso = Some(id.clone());
    guardar_metadatos_perfil(dir_datos, &metadatos)?;

    preparar_libro_para_traslado(&ruta_local)?;

    fs::rename(&ruta_local, &ruta_usuario)
        .map_err(|e| format!("Error reclamando libro local: {e}"))?;

    // Registrar que el reclamo finalizó
    metadatos.libro_local_reclamado_por = Some(id);
    metadatos.reclamo_en_curso = None;

    guardar_metadatos_perfil(dir_datos, &metadatos)?;

    Ok(ruta_usuario)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_identificadores_validos() {
        assert!(sanitizar_usuario_id("usuario_123").is_ok());
        assert!(sanitizar_usuario_id("user-abc").is_ok());
        assert!(sanitizar_usuario_id("12345").is_ok());
    }

    #[test]
    fn rechaza_identificadores_inseguros() {
        assert!(sanitizar_usuario_id("").is_err());
        assert!(sanitizar_usuario_id("../otro").is_err());
        assert!(sanitizar_usuario_id("usuario/otro").is_err());
        assert!(sanitizar_usuario_id("usuario\\otro").is_err());
        assert!(sanitizar_usuario_id("usuario.txt").is_err());
    }

    #[test]
    fn construye_rutas_correctamente() {
        let base = Path::new("datos");

        assert_eq!(
            ruta_libro_local(base),
            base.join("cuentas_claras_libro.db")
        );

        assert_eq!(
            ruta_libro_usuario(base, "user-1").unwrap(),
            base.join("libros_usuarios").join("libro_user-1.db")
        );
    }

    #[test]
    fn primer_usuario_reclama_libro_y_segundo_queda_aislado() {
        let dir = std::env::temp_dir().join(format!(
            "cuentas_claras_gestor_{}",
            uuid::Uuid::new_v4()
        ));

        fs::create_dir_all(&dir).unwrap();

        // Crear un libro invitado con un dato de prueba.
        let ruta_local = ruta_libro_local(&dir);

        {
            let conexion = rusqlite::Connection::open(&ruta_local).unwrap();
            conexion.execute_batch(
                "CREATE TABLE prueba (valor TEXT NOT NULL);
                 INSERT INTO prueba VALUES ('dato_de_ana');"
            ).unwrap();
        }

        // El primer usuario reclama el libro existente.
        let ruta_ana = resolver_ruta_para_usuario(&dir, Some("ana")).unwrap();

        assert!(ruta_ana.exists());
        assert!(!ruta_local.exists());

        let conexion_ana = rusqlite::Connection::open(&ruta_ana).unwrap();

        let valor: String = conexion_ana
            .query_row("SELECT valor FROM prueba", [], |fila| fila.get(0))
            .unwrap();

        assert_eq!(valor, "dato_de_ana");
        drop(conexion_ana);

        // Otro usuario obtiene una ruta independiente.
        let ruta_beto = resolver_ruta_para_usuario(&dir, Some("beto")).unwrap();

        assert_ne!(ruta_ana, ruta_beto);
        assert!(!ruta_beto.exists());

        // Un nuevo libro invitado también es independiente.
        let nueva_ruta_local = resolver_ruta_para_usuario(&dir, None).unwrap();

        assert_eq!(nueva_ruta_local, ruta_local);
        assert!(!nueva_ruta_local.exists());

        // Ana recupera su libro sin perder datos.
        let ruta_ana_nueva =
            resolver_ruta_para_usuario(&dir, Some("ana")).unwrap();

        assert_eq!(ruta_ana, ruta_ana_nueva);

        let metadatos = leer_metadatos_perfil(&dir).unwrap();
        assert_eq!(
            metadatos.libro_local_reclamado_por.as_deref(),
            Some("ana")
        );
        assert!(metadatos.reclamo_en_curso.is_none());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn recupera_reclamo_interrumpido_sin_sesion() {
        let dir = std::env::temp_dir().join(format!(
            "cuentas_claras_recuperacion_{}",
            uuid::Uuid::new_v4()
        ));

        fs::create_dir_all(&dir).unwrap();

        let ruta_local = ruta_libro_local(&dir);
        let ruta_ana = ruta_libro_usuario(&dir, "ana").unwrap();

        fs::create_dir_all(ruta_ana.parent().unwrap()).unwrap();

        // Simular que SQLite ya fue trasladado.
        {
            let conexion = rusqlite::Connection::open(&ruta_local).unwrap();
            conexion.execute_batch(
                "CREATE TABLE prueba (valor TEXT);
                 INSERT INTO prueba VALUES ('datos originales');"
            ).unwrap();
        }

        fs::rename(&ruta_local, &ruta_ana).unwrap();

        // Simular que la aplicación se cerró antes de
        // completar la actualización de metadatos.
        guardar_metadatos_perfil(
            &dir,
            &MetadatosPerfil {
                libro_local_reclamado_por: None,
                reclamo_en_curso: Some("ana".into()),
                ultimo_usuario_autenticado: None,
            },
        )
        .unwrap();

        // La app arranca SIN sesión.
        let ruta_invitado =
            resolver_ruta_para_usuario(&dir, None).unwrap();

        assert_eq!(ruta_invitado, ruta_local);

        // El libro de Ana sigue intacto.
        assert!(ruta_ana.exists());

        let conexion = rusqlite::Connection::open(&ruta_ana).unwrap();

        let valor: String = conexion
            .query_row("SELECT valor FROM prueba", [], |fila| fila.get(0))
            .unwrap();

        assert_eq!(valor, "datos originales");
        drop(conexion);

        // La recuperación completó los metadatos.
        let metadatos = leer_metadatos_perfil(&dir).unwrap();

        assert_eq!(
            metadatos.libro_local_reclamado_por.as_deref(),
            Some("ana")
        );
        assert!(metadatos.reclamo_en_curso.is_none());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn detecta_cambio_de_generacion() {
        let dir = std::env::temp_dir().join(format!(
            "cuentas_claras_generacion_{}",
            uuid::Uuid::new_v4()
        ));

        let mut estado = EstadoLibros::nuevo(dir.clone()).unwrap();

        let generacion_anterior = estado.generacion();

        assert!(
            estado.verificar_generacion(generacion_anterior).is_ok()
        );

        estado.cambiar_perfil(Some("ana")).unwrap();

        assert!(
            estado.verificar_generacion(generacion_anterior).is_err()
        );

        assert!(
            estado.verificar_generacion(estado.generacion()).is_ok()
        );

        drop(estado);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn contexto_libro_refleja_cambio_de_perfil() {
        let dir = std::env::temp_dir().join(format!(
            "cuentas_claras_contexto_{}",
            uuid::Uuid::new_v4()
        ));

        let mut estado = EstadoLibros::nuevo(dir.clone()).unwrap();

        let inicial = estado.contexto_libro().unwrap();
        assert_eq!(inicial.usuario_id, None);

        estado.cambiar_perfil(Some("ana")).unwrap();

        let actual = estado.contexto_libro().unwrap();

        assert_eq!(actual.usuario_id.as_deref(), Some("ana"));
        assert_ne!(inicial.generacion, actual.generacion);

        assert!(
            estado.verificar_generacion(inicial.generacion).is_err()
        );

        drop(estado);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn primer_login_sin_libro_local_no_deja_reclamo_pendiente() {
        let dir = std::env::temp_dir().join(format!(
            "cuentas_claras_sin_libro_{}",
            uuid::Uuid::new_v4()
        ));

        fs::create_dir_all(&dir).unwrap();

        // No existe todavía ninguna base de datos.
        assert!(!ruta_libro_local(&dir).exists());

        // Ana inicia sesión por primera vez.
        let ruta_ana =
            resolver_ruta_para_usuario(&dir, Some("ana")).unwrap();

        assert_eq!(
            ruta_ana,
            ruta_libro_usuario(&dir, "ana").unwrap()
        );

        // Se registró el propietario, pero sin reclamo pendiente.
        let metadatos = leer_metadatos_perfil(&dir).unwrap();

        assert_eq!(
            metadatos.libro_local_reclamado_por.as_deref(),
            Some("ana")
        );
        assert!(metadatos.reclamo_en_curso.is_none());

        // Simular el arranque posterior, todavía sin sesión.
        let ruta_invitado =
            resolver_ruta_para_usuario(&dir, None).unwrap();

        assert_eq!(ruta_invitado, ruta_libro_local(&dir));

        // Beto recibe otra ruta y no reclama el libro de Ana.
        let ruta_beto =
            resolver_ruta_para_usuario(&dir, Some("beto")).unwrap();

        assert_ne!(ruta_ana, ruta_beto);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn abrir_respaldo_offline_usa_ultimo_usuario_o_invitado() {
        let dir = std::env::temp_dir().join(format!(
            "cuentas_claras_respaldo_offline_{}",
            uuid::Uuid::new_v4()
        ));

        fs::create_dir_all(&dir).unwrap();

        let mut pendiente_sin_previo = EstadoLibros::nuevo_con_sesion_pendiente(dir.clone());
        assert!(pendiente_sin_previo.contexto_libro().is_err());
        pendiente_sin_previo.abrir_respaldo_offline().unwrap();
        assert_eq!(pendiente_sin_previo.contexto_libro().unwrap().usuario_id, None);
        drop(pendiente_sin_previo);

        let mut pendiente_con_ana = EstadoLibros::nuevo_con_sesion_pendiente(dir.clone());
        pendiente_con_ana.guardar_ultimo_usuario_autenticado(Some("ana")).unwrap();
        pendiente_con_ana.abrir_respaldo_offline().unwrap();
        let ctx = pendiente_con_ana.contexto_libro().unwrap();
        assert_eq!(ctx.usuario_id.as_deref(), Some("ana"));
        assert!(!pendiente_con_ana.sesion_verificada());

        drop(pendiente_con_ana);
        fs::remove_dir_all(&dir).unwrap();
    }
}
