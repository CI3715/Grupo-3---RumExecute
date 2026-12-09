//! Configuración centralizada de la URL base del servidor backend (Entrega 10).
//! Prioriza variables configuradas en entorno o tiempo de compilación y usa por
//! defecto la instancia HTTPS de producción (nunca `localhost`).

use std::env;
use std::time::Duration;

pub const URL_API_PRODUCCION_DEFECTO: &str = "https://grupo-3-rumexecute.onrender.com";

/// Resuelve la URL base del backend eliminando espacios y barras finales.
pub fn resolver_url_base_backend(
    runtime_api_url: Option<&str>,
    runtime_backend_url: Option<&str>,
    compile_api_url: Option<&str>,
) -> String {
    let candidata = runtime_api_url
        .or(runtime_backend_url)
        .or(compile_api_url)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    candidata
        .unwrap_or(URL_API_PRODUCCION_DEFECTO)
        .trim_end_matches('/')
        .to_string()
}

/// Obtiene la URL base del backend activa para esta compilación/ejecución.
pub fn url_base_backend() -> String {
    let runtime_api = env::var("CUENTAS_CLARAS_API_URL").ok();
    let runtime_backend = env::var("BACKEND_URL").ok();
    let compile_api = option_env!("CUENTAS_CLARAS_API_URL");

    resolver_url_base_backend(
        runtime_api.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        runtime_backend
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        compile_api.map(str::trim).filter(|s| !s.is_empty()),
    )
}

/// Construye la URL completa de un endpoint asegurando una única barra separadora.
pub fn construir_url_endpoint(ruta: &str) -> String {
    let base = url_base_backend();
    let ruta_limpia = ruta.trim_start_matches('/');
    format!("{base}/{ruta_limpia}")
}

/// Construye un cliente HTTP `reqwest` con timeout explícito para evitar bloqueos offline.
pub fn cliente_http(timeout_segs: u64) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_segs))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_por_defecto_es_https_produccion_y_no_localhost() {
        let url = resolver_url_base_backend(None, None, None);
        assert_eq!(url, "https://grupo-3-rumexecute.onrender.com");
        assert!(url.starts_with("https://"));
        assert!(!url.contains("localhost"));
        assert!(!url.contains("127.0.0.1"));
    }

    #[test]
    fn ignora_cadenas_vacias_y_recorta_barra_final() {
        let url_vacia = resolver_url_base_backend(Some("   "), Some(""), Some(""));
        assert_eq!(url_vacia, URL_API_PRODUCCION_DEFECTO);

        let url_con_barra = resolver_url_base_backend(
            None,
            None,
            Some("  https://api.ejemplo.com///  "),
        );
        assert_eq!(url_con_barra, "https://api.ejemplo.com");
    }

    #[test]
    fn prioriza_runtime_y_compile_time_correctamente() {
        let solo_compile = resolver_url_base_backend(
            None,
            None,
            Some("https://staging.ejemplo.com/"),
        );
        assert_eq!(solo_compile, "https://staging.ejemplo.com");

        let con_runtime = resolver_url_base_backend(
            Some("https://override.ejemplo.com/"),
            Some("https://legacy.ejemplo.com/"),
            Some("https://staging.ejemplo.com/"),
        );
        assert_eq!(con_runtime, "https://override.ejemplo.com");
    }

    #[test]
    fn construir_url_endpoint_no_duplica_barras() {
        let ep1 = construir_url_endpoint("/ping");
        let ep2 = construir_url_endpoint("ping");
        assert_eq!(ep1, ep2);
        assert!(ep1.ends_with("/ping"));
        assert!(!ep1.contains("//ping"));
    }
}
