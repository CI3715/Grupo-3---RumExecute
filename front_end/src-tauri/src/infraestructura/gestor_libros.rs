use std::path::{Path, PathBuf};

const NOMBRE_LIBRO_LOCAL: &str = "cuentas_claras_libro.db";
const CARPETA_LIBROS: &str = "libros_usuarios";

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
}
