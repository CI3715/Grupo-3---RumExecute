use std::sync::Mutex;

use super::cliente_auth;
use super::gestor_libros::{CoordinadorSesion, EstadoLibros};
use super::cliente_auth::{EntradaLogin, RespuestaSesion};

pub async fn iniciar_sesion(
    entrada: EntradaLogin,
    estado_libros: &Mutex<EstadoLibros>,
    coordinador: &CoordinadorSesion,
) -> Result<RespuestaSesion, String> {
    // Impedir transiciones simultáneas de sesión.
    let _permiso = coordinador.bloqueo.write().await;

    // Por ahora, requerimos cerrar la sesión anterior
    // antes de iniciar otra.
    if cliente_auth::obtener_token_keyring()?.is_some() {
        return Err("Ya existe una sesión guardada. Cierra sesión primero.".into());
    }

    {
        let estado = estado_libros
            .lock()
            .map_err(|e| format!("Error accediendo al gestor: {e}"))?;

        if estado.perfil_activo().is_some() {
            return Err("Ya existe un perfil activo. Cierra sesión primero.".into());
        }
    }

    // Autenticar sin modificar todavía el Keyring.
    let respuesta = cliente_auth::peticion_login(entrada).await?;

    // Obtener la identidad autenticada.
    let usuario_id = &respuesta.usuario.id;

    // Activar el libro correspondiente.
    {
        let mut estado = estado_libros
            .lock()
            .map_err(|e| format!("Error accediendo al gestor: {e}"))?;

        estado.cambiar_perfil(Some(usuario_id))?;
    }

    // Guardar la sesión después de abrir el libro.
    if let Err(error) =
        cliente_auth::guardar_token_keyring(&respuesta.access_token)
    {
        // Si falla el Keyring, intentar volver al modo local.
        let recuperacion = estado_libros
            .lock()
            .map_err(|e| format!("Error recuperando el gestor: {e}"))
            .and_then(|mut estado| estado.cambiar_perfil(None));

        // No conservar un token de una sesión fallida.
        let _ = cliente_auth::borrar_token_keyring();

        return Err(match recuperacion {
            Ok(()) => format!("No se pudo guardar la sesión: {error}"),
            Err(error_recuperacion) => format!(
                "No se pudo guardar la sesión: {error}. \
                 Tampoco se pudo restaurar el libro local: \
                 {error_recuperacion}"
            ),
        });
    }

    Ok(respuesta)
}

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

pub async fn restaurar_sesion(
    estado_libros: &Mutex<EstadoLibros>,
    coordinador: &CoordinadorSesion,
) -> Result<cliente_auth::DatosUsuario, String> {
    // Impedir que otra transición de sesión ocurra ientras verificamos la identidad.
    let _permiso = coordinador.bloqueo.write().await;

    // Recuperar las credenciales guardadas.
    let token = cliente_auth::obtener_token_keyring()?
        .ok_or_else(|| "No hay una sesión activa guardada.".to_string())?;

    // Consultar al backend quién es el propietario del token.
    let usuario = match cliente_auth::peticion_perfil_propio(&token).await {
        Ok(usuario) => usuario,

        Err(error) => {
            // En la implementación actual, cliente_auth borra el token cuando el backend responde
            // HTTP 401. Si el token ya no existe, volvemos a invitado.
            if cliente_auth::obtener_token_keyring()?.is_none() {
                let mut estado = estado_libros
                    .lock()
                    .map_err(|e| format!("Error accediendo al gestor: {e}"))?;

                estado.cambiar_perfil(None)?;
            }

            // Si fue un problema de conexión, no cambiamos el libro y conservamos la sesión para reintentar.
            return Err(error);
        }
    };

    // Activar exclusivamente el libro del usuario verificado.
    let mut estado = estado_libros
        .lock()
        .map_err(|e| format!("Error accediendo al gestor: {e}"))?;

    estado.cambiar_perfil(Some(&usuario.id))?;

    Ok(usuario)
}