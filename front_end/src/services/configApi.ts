export const URL_API_PRODUCCION_DEFECTO = "https://grupo-3-rumexecute.onrender.com";

/**
 * Resuelve la URL base del servidor backend recortando espacios y barras finales.
 * En builds de Release nunca apunta a localhost salvo anulación explícita.
 */
export function resolverUrlBaseApi(envUrl?: string): string {
  const limpia =
    typeof envUrl === "string" ? envUrl.trim().replace(/\/+$/, "") : "";
  return limpia || URL_API_PRODUCCION_DEFECTO;
}

/**
 * Devuelve la URL base configurada en tiempo de compilación mediante
 * `NEXT_PUBLIC_CUENTAS_CLARAS_API_URL`, o el servidor HTTPS de producción por defecto.
 */
export function obtenerUrlBaseApi(): string {
  return resolverUrlBaseApi(process.env.NEXT_PUBLIC_CUENTAS_CLARAS_API_URL);
}
