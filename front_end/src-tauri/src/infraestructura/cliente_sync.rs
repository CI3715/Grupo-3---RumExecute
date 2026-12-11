//! Cliente HTTP de Sincronización Unidireccional y Despacho Offline (Entrega 7).
//! Conecta con GET /cambios?desde=<cursor> y POST /grupos/{id}/gastos con Header Idempotency-Key.

use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

use super::config_api::{cliente_http, construir_url_endpoint};
use super::sqlite_repo::{EventoServidorRecibido, OperacionGastoOffline};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespuestaCambiosBackend {
    pub eventos: Vec<EventoServidorRecibido>,
    pub nuevo_cursor: i64,
    pub quedan_mas: bool,
}

pub async fn peticion_obtener_cambios(
    desde: i64,
    token: &str,
) -> Result<RespuestaCambiosBackend, String> {
    let client = cliente_http(20);
    let url = construir_url_endpoint(&format!("/cambios?desde={desde}"));

    let resp = client
        .get(&url)
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| format!("Error conectando con el servidor: {e}"))?;

    let status = resp.status();
    if status.is_success() {
        resp.json::<RespuestaCambiosBackend>()
            .await
            .map_err(|e| format!("Error deserializando cambios del servidor: {e}"))
    } else {
        if status.as_u16() == 401 {
            return Err("Tu sesión venció, inicia sesión de nuevo.".to_string());
        }
        let error_body = resp.text().await.unwrap_or_default();
        Err(format!("Error del servidor (código {status}): {error_body}"))
    }
}

pub async fn peticion_enviar_gasto_offline(
    operacion: &OperacionGastoOffline,
    token: &str,
) -> Result<serde_json::Value, String> {
    let client = cliente_http(20);
    let url = construir_url_endpoint(&format!("/grupos/{}/gastos", operacion.grupo_id));

    let mut headers = HeaderMap::new();
    if let Ok(val) = HeaderValue::from_str(&operacion.idempotency_key) {
        headers.insert("Idempotency-Key", val);
    }

    let monto_dec: rust_decimal::Decimal = operacion
        .monto
        .parse()
        .map_err(|e| format!("Monto inválido en gasto offline: {e}"))?;

    let mut body = serde_json::json!({
        "concepto": operacion.concepto,
        "monto": monto_dec,
        "pagador_id": operacion.pagador_id,
        "regla_division": operacion.regla_division,
        "participantes": operacion.participantes,
    });

    if let Some(valores) = &operacion.valores {
        body["valores"] = serde_json::to_value(valores).unwrap_or(serde_json::Value::Null);
    }

    let resp = client
        .post(&url)
        .headers(headers)
        .bearer_auth(&token)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Sin conexión al servidor: {e}"))?;

    let status = resp.status();
    if status.is_success() {
        resp.json::<serde_json::Value>()
            .await
            .map_err(|e| format!("Error deserializando respuesta: {e}"))
    } else {
        if status.as_u16() == 401 {
            return Err("Tu sesión venció, inicia sesión de nuevo.".to_string());
        }
        let error_body = resp.text().await.unwrap_or_default();
        Err(format!("Error del servidor ({status}): {error_body}"))
    }
}
