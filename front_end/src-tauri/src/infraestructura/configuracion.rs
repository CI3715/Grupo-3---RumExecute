const URL_BACKEND_PRODUCCION: &str = "https://grupo-3-rumexecute.onrender.com";

pub(crate) fn obtener_url_base_backend() -> String {
    option_env!("BACKEND_URL")
        .unwrap_or(URL_BACKEND_PRODUCCION)
        .trim_end_matches('/')
        .to_string()
}
