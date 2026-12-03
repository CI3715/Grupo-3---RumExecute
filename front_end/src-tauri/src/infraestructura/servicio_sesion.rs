use std::sync::Mutex;

use super::cliente_auth;
use super::gestor_libros::{CoordinadorSesion, EstadoLibros};

/// Cierra la sesión actual y vuelve al libro local.
pub async fn cerrar_sesion(
    estado_libros: &Mutex<EstadoLibros>,
    coordinador: &CoordinadorSesion,
) -> Result<(), String> {
    // Impedir que las sincronizaciones cambien datos
    // mientras se realiza la transición de sesión.
    let _permiso = coordinador.bloqueo.write().await;

    // Eliminar las credenciales de la sesión actual.
    cliente_auth::borrar_token_keyring()?;

    // Cambiar al libro del invitado.
    let mut estado = estado_libros
        .lock()
        .map_err(|e| format!("Error accediendo al gestor de libros: {e}"))?;

    estado.cambiar_perfil(None)?;

    Ok(())
}
