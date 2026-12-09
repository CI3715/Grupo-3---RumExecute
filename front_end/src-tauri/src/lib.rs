pub mod aplicacion;
pub mod comandos;
pub mod comandos_sincronizacion;
pub mod dominio;
pub mod infraestructura;

use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Mutex;
use std::time::Instant;
use tauri::Manager;

use infraestructura::config_api::{cliente_http, construir_url_endpoint};
use infraestructura::gestor_libros::EstadoLibros;
use infraestructura::gestor_libros::CoordinadorSesion;
use infraestructura::cliente_auth::obtener_token_keyring;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingBackendResponse {
    pub estado: String,
    pub mensaje: String,
    pub version: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    pub estado: String,
    pub mensaje: String,
    pub version: String,
    pub timestamp: String,
    pub latencia_ms: u64,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Función que ejecuta la petición HTTP GET a /ping en el servidor backend,
/// mide la latencia de respuesta y deserializa el resultado.
#[tauri::command]
async fn ping_servidor() -> Result<PingResult, String> {
    let inicio = Instant::now();
    let url = construir_url_endpoint("/ping");

    let response = cliente_http(10)
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("No se pudo conectar con el servidor backend en {}. Asegúrese de que el servidor esté activo. Detalle: {}", url, e))?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "El servidor backend respondió con error HTTP {}",
            status
        ));
    }

    let backend_data = response
        .json::<PingBackendResponse>()
        .await
        .map_err(|e| format!("Error al procesar la respuesta JSON del servidor: {}", e))?;

    let latencia_ms = inicio.elapsed().as_millis() as u64;

    Ok(PingResult {
        estado: backend_data.estado,
        mensaje: backend_data.mensaje,
        version: backend_data.version,
        timestamp: backend_data.timestamp,
        latencia_ms,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let directorio_datos = app.path().app_data_dir()?;
            fs::create_dir_all(&directorio_datos)?;
            let estado_libros = match obtener_token_keyring()
                .map_err(std::io::Error::other)?
            {
                Some(_) => {
                    // Existe una sesión guardada, pero todavía no conocemos su identidad verificada
                    EstadoLibros::nuevo_con_sesion_pendiente(directorio_datos)
                }

                None => {
                    // No hay sesión: abrir directamente el libro local
                    EstadoLibros::nuevo(directorio_datos)
                        .map_err(std::io::Error::other)?
                }
            };
            app.manage(Mutex::new(estado_libros));
            app.manage(CoordinadorSesion::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            ping_servidor,
            comandos::listar_monedas,
            comandos::crear_moneda,
            comandos::cambiar_moneda_base,
            comandos::registrar_tasa,
            comandos::eliminar_tasa,
            comandos::listar_historial_tasas,
            comandos::consultar_patrimonio,
            comandos::consultar_evolucion_patrimonio,
            comandos::consultar_evolucion_mensual,
            comandos::listar_cuentas,
            comandos::crear_cuenta,
            comandos::registrar_movimiento,
            comandos::corregir_movimiento,
            comandos::obtener_detalle_cuenta,
            comandos::crear_categoria,
            comandos::listar_categorias,
            comandos::registrar_usuario,
            comandos::iniciar_sesion,
            comandos::obtener_perfil_propio,
            comandos::cerrar_sesion,
            comandos::obtener_token_sesion,
            comandos::elegir_cuenta_grupo,
            comandos::sincronizar_cambios,
            comandos::reiniciar_cursor,
            comandos::despachar_cola_offline,
            comandos::encolar_gasto_offline,
            comandos::listar_cola_offline,
            comandos::listar_partes_pendientes,
            comandos::obtener_cuenta_grupo,
            comandos::obtener_contexto_libro,
            comandos::listar_categorias_arbol,
            comandos::crear_subcategoria,
            comandos::renombrar_categoria,
            comandos::archivar_categoria,
            comandos::eliminar_categoria,
            comandos::definir_presupuesto,
            comandos::quitar_presupuesto,
            comandos::consultar_presupuestos_mes,
            comandos::consultar_gasto_por_categoria,
            comandos::sugerir_categoria,
            comandos::registrar_movimiento_con_avisos,
            comandos::obtener_moneda_base,
            comandos::obtener_version_app,
            comandos_sincronizacion::exportar_copia_seguridad,
            comandos_sincronizacion::importar_copia_seguridad,
            comandos_sincronizacion::obtener_configuracion_sincronizacion,
            comandos_sincronizacion::configurar_destino_sincronizacion,
            comandos_sincronizacion::guardar_frase_paso_sincronizacion,
            comandos_sincronizacion::actualizar_credenciales_git,
            comandos_sincronizacion::sincronizar_libro_personal
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
