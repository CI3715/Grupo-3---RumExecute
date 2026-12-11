const URL_PRODUCCION = "https://grupo-3-rumexecute.onrender.com";
const URL_CONFIGURADA = process.env.NEXT_PUBLIC_CUENTAS_CLARAS_API_URL;

export const BACKEND_URL = (URL_CONFIGURADA?.trim() || URL_PRODUCCION).replace(/\/+$/, "");
