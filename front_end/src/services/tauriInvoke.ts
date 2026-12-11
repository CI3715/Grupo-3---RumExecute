import { invoke as invokeNativo } from "@tauri-apps/api/core";
import { obtenerContextoLibroActivo } from "./contextoLibroActivo";

/**
 * Punto único de acceso a comandos de Rust que utilizan la base SQLite activa.
 * Nunca deducir una generación leyendo una sesión pasada de localStorage.
 */
const COMANDOS_LIBRO = new Set<string>([
  "listar_monedas", "crear_moneda", "cambiar_moneda_base", "registrar_tasa",
  "eliminar_tasa", "listar_historial_tasas", "consultar_patrimonio",
  "consultar_evolucion_patrimonio", "consultar_evolucion_mensual",
  "listar_cuentas", "crear_cuenta", "registrar_movimiento", "corregir_movimiento",
  "obtener_detalle_cuenta", "crear_categoria", "listar_categorias",
  "elegir_cuenta_grupo", "sincronizar_cambios", "reiniciar_cursor",
  "despachar_cola_offline", "encolar_gasto_offline", "listar_cola_offline",
  "listar_partes_pendientes", "obtener_cuenta_grupo", "listar_categorias_arbol",
  "crear_subcategoria", "renombrar_categoria", "archivar_categoria",
  "eliminar_categoria", "definir_presupuesto", "quitar_presupuesto",
  "consultar_presupuestos_mes", "consultar_gasto_por_categoria",
  "sugerir_categoria", "registrar_movimiento_con_avisos", "obtener_moneda_base",
  "exportar_copia_seguridad", "importar_copia_seguridad",
  "obtener_configuracion_sincronizacion", "configurar_destino_sincronizacion",
  "guardar_frase_paso_sincronizacion", "actualizar_credenciales_git",
  "sincronizar_libro_personal", "obtener_token_sesion",
]);

export async function invoke<T>(
  comando: string,
  argumentos?: Record<string, unknown>,
): Promise<T> {
  if (!COMANDOS_LIBRO.has(comando)) {
    return await invokeNativo<T>(comando, argumentos);
  }

  const contexto = obtenerContextoLibroActivo();
  if (!contexto) {
    throw new Error("El libro todavía no está preparado.");
  }

  const generacionSolicitada = argumentos?.generacionLibro;
  if (
    generacionSolicitada !== undefined &&
    generacionSolicitada !== contexto.generacion
  ) {
    throw new Error("La sesión cambió durante la operación.");
  }

  return await invokeNativo<T>(comando, {
    ...argumentos,
    generacionLibro: contexto.generacion,
  });
}
