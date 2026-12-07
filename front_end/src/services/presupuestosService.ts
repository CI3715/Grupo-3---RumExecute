"use client";

import { invoke } from "@tauri-apps/api/core";
import { MovimientoItem } from "../components/modals/ModalCorregirMovimiento";
import { CuentaItem } from "../views/cuentas/ListaCuentas";
import { TasaCambioItem } from "../types/tasas";

const enTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export function extraerMensajeErrorTauri(e: any): string {
  if (typeof e === "string") return e;
  if (e?.Validacion?.mensaje) return String(e.Validacion.mensaje);
  if (typeof e?.Tecnico === "string") return e.Tecnico;
  if (e?.mensaje) return String(e.mensaje);
  if (e?.message) return String(e.message);
  try {
    return JSON.stringify(e);
  } catch {
    return "Ocurrió un error inesperado.";
  }
}

export interface AvisoPresupuestoRust {
  id_categoria: string;
  nombre_categoria: string;
  tipo_aviso: "umbral_alcanzado" | "limite_excedido";
  moneda_base: string;
  monto_limite: string | number;
  monto_gastado: string | number;
  umbral_porcentaje: number;
  porcentaje_consumido: number;
  monto_excedido: string | number | null;
  mensaje: string;
}

export function mapearAvisosPresupuestoTauri(
  avisos: AvisoPresupuestoRust[] | undefined | null
): AvisoCrucePresupuesto[] {
  if (!Array.isArray(avisos)) return [];
  return avisos.map((av) => ({
    categoria_ruta: av.nombre_categoria,
    estado: av.tipo_aviso === "limite_excedido" ? "excedido" : "cerca_del_limite",
    porcentaje: Number(av.porcentaje_consumido) || 0,
    gastado: Number(av.monto_gastado) || 0,
    limite: Number(av.monto_limite) || 0,
    monto_excedido: av.monto_excedido !== null ? Number(av.monto_excedido) || 0 : 0,
    moneda: av.moneda_base || "USD",
  }));
}

export type TipoCategoriaArbol = "gasto" | "ingreso";

export interface CategoriaNodo {
  id: string;
  nombre: string;
  tipo: TipoCategoriaArbol;
  id_padre: string | null;
  archivada: boolean;
  de_fabrica?: boolean;
  hermana_duplicada?: boolean;
}

export interface PresupuestoMensualItem {
  id: string;
  id_categoria: string;
  monto_limite: number;
  moneda_base: string;
  umbral_porcentaje: number;
  mes_inicio: string; // YYYY-MM
  mes_fin?: string | null; // YYYY-MM exclusivo si se reemplazó o quitó
}

export type EstadoPresupuesto = "en_orden" | "cerca_del_limite" | "excedido" | "tasa_faltante";

export interface AvancePresupuestoItem {
  presupuesto: PresupuestoMensualItem;
  categoria_nombre: string;
  categoria_ruta: string;
  gastado: number | null;
  porcentaje_redondeado: number | null;
  estado: EstadoPresupuesto;
  monto_excedido: number;
  tasa_faltante?: { origen: string; destino: string; fecha: string } | null;
}

export interface AvisoCrucePresupuesto {
  categoria_ruta: string;
  estado: "cerca_del_limite" | "excedido";
  porcentaje: number;
  gastado: number;
  limite: number;
  monto_excedido: number;
  moneda: string;
}

export interface DesgloseSubcategoriaInforme {
  id_categoria: string;
  nombre: string;
  archivada: boolean;
  total: number;
}

export interface FilaInformeCategoria {
  id_categoria: string;
  nombre: string;
  archivada: boolean;
  total: number | null;
  subcategorias: DesgloseSubcategoriaInforme[];
  limite?: number | null;
  moneda_limite?: string | null;
  estado_presupuesto?: EstadoPresupuesto | null;
  porcentaje_presupuesto?: number | null;
  tasa_faltante?: { origen: string; destino: string; fecha: string } | null;
}

export interface SugerenciaCategoriaResultado {
  id_categoria: string;
  nombre_categoria: string;
  nombre_completo: string;
  motivo: string;
}

interface PresupuestoRust {
  id_categoria: string;
  monto_limite: {
    cantidad: string | number;
    moneda: string;
  };
  umbral_porcentaje: number;
  mes_inicio: string;
}

interface ResumenPresupuestoRust {
  id_categoria: string;
  nombre_categoria: string;
  id_padre: string | null;
  moneda_base: string;
  monto_limite: string | number;
  umbral_porcentaje: number;
  mes_inicio: string;
  gastado: string | number | null;
  porcentaje_consumido: number | null;
  estado:
    | { estado: "en_orden" }
    | { estado: "cerca_del_limite" }
    | {
        estado: "excedido";
        monto_excedido: {
          cantidad: string | number;
          moneda: string;
        };
      }
    | null;
  tasas_faltantes: Array<{
    moneda_origen: string;
    moneda_destino: string;
    fecha: string;
    mensaje: string;
  }>;
}

const STORAGE_KEY_CATS_ARBOL = "cuentas_claras_e9_categorias_arbol_v1";
const STORAGE_KEY_PRESUPUESTOS = "cuentas_claras_e9_presupuestos_v1";
const STORAGE_KEY_CATEGORIA_GRUPO = "cuentas_claras_e9_categoria_grupo_v1";
const STORAGE_KEY_AVISOS_EMITIDOS = "cuentas_claras_e9_avisos_cruce_v1";

const CATEGORIAS_FABRICA_BASE: CategoriaNodo[] = [
  { id: "cat-alimentacion", nombre: "Alimentación", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-transporte", nombre: "Transporte", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-vivienda", nombre: "Vivienda", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-servicios", nombre: "Servicios", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-salud", nombre: "Salud", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-educacion", nombre: "Educación", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-entretenimiento", nombre: "Entretenimiento", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-ropa", nombre: "Ropa", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-otros-gastos", nombre: "Otros gastos", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-salario", nombre: "Salario", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-trabajo-indep", nombre: "Trabajo independiente", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-ventas", nombre: "Ventas", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-intereses", nombre: "Intereses", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-reembolso", nombre: "Reembolso", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-regalo", nombre: "Regalo", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-otros-ingresos", nombre: "Otros ingresos", tipo: "ingreso", id_padre: null, archivada: false, de_fabrica: true },
];

const PALABRAS_VACIAS = new Set([
  "con", "para", "por", "los", "las", "una", "uno", "unos", "unas",
  "del", "que", "sin", "sus", "mas", "muy", "este", "esta", "estos",
  "estas", "ese", "esa", "pago", "compra", "gasto",
]);

const DICCIONARIO_FABRICA: Array<{ palabras: string[]; categoria: string; subcategoria?: string }> = [
  { palabras: ["farmacia", "medicina", "medicamento", "doctor", "consulta", "clinica", "hospital", "laboratorio", "odontologo"], categoria: "Salud" },
  { palabras: ["gasolina", "combustible", "bomba"], categoria: "Transporte", subcategoria: "Gasolina" },
  { palabras: ["taxi", "uber", "ridery", "yummy", "pasaje", "metro", "autobus", "estacionamiento", "peaje"], categoria: "Transporte" },
  { palabras: ["supermercado", "mercado", "abasto", "automercado", "verduras", "frutas", "carniceria", "panaderia"], categoria: "Alimentación", subcategoria: "Mercado" },
  { palabras: ["restaurante", "pizza", "hamburguesa", "almuerzo", "cena", "desayuno", "cafe", "cafeteria", "sushi", "arepa"], categoria: "Alimentación", subcategoria: "Restaurantes" },
  { palabras: ["delivery", "domicilio", "pedidosya"], categoria: "Alimentación", subcategoria: "Delivery" },
  { palabras: ["internet", "wifi", "cantv", "fibra", "electricidad", "luz", "agua", "telefono", "saldo", "plan"], categoria: "Servicios" },
  { palabras: ["alquiler", "renta", "condominio", "hipoteca"], categoria: "Vivienda" },
  { palabras: ["cine", "netflix", "spotify", "concierto", "teatro", "juego", "videojuego"], categoria: "Entretenimiento" },
  { palabras: ["universidad", "colegio", "matricula", "libro", "curso", "taller", "cuaderno"], categoria: "Educación" },
  { palabras: ["camisa", "pantalon", "zapatos", "ropa", "tienda"], categoria: "Ropa" },
];

export function normalizarTexto(texto: string): string {
  return texto
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^\p{L}\p{N}\s]/gu, " ")
    .replace(/\s+/g, " ")
    .trim();
}

export function extraerPalabrasSignificativas(texto: string): string[] {
  const norm = normalizarTexto(texto);
  if (!norm) return [];
  return Array.from(
    new Set(
      norm
        .split(" ")
        .filter((w) => w.length >= 3 && !PALABRAS_VACIAS.has(w))
    )
  );
}

export function obtenerMesActualISO(): string {
  const hoy = new Date();
  const y = hoy.getFullYear();
  const m = String(hoy.getMonth() + 1).padStart(2, "0");
  return `${y}-${m}`;
}

export function obtenerRangoMesActualISO(): { desde: string; hasta: string } {
  const hoy = new Date();
  const y = hoy.getFullYear();
  const m = hoy.getMonth();
  const primero = `${y}-${String(m + 1).padStart(2, "0")}-01`;
  const ultimoDia = new Date(y, m + 1, 0).getDate();
  const ultimo = `${y}-${String(m + 1).padStart(2, "0")}-${String(ultimoDia).padStart(2, "0")}`;
  return { desde: primero, hasta: ultimo };
}

function limpiarEmojiInicio(nombre: string): string {
  return nombre.replace(/^(\p{Extended_Pictographic}\s*)+/u, "").trim();
}

function leerCategoriasLocales(
  categoriasGastoPlanas: string[] = [],
  categoriasIngresoPlanas: string[] = []
): CategoriaNodo[] {
  let lista: CategoriaNodo[] = [];
  if (typeof window !== "undefined") {
    try {
      const raw = localStorage.getItem(STORAGE_KEY_CATS_ARBOL);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed) && parsed.length > 0) {
          lista = parsed;
        }
      }
    } catch {}
  }

  if (lista.length === 0) {
    lista = CATEGORIAS_FABRICA_BASE.map((c) => ({ ...c }));
  }

  // Integrar categorías personalizadas ya creadas en Entregas 3–8
  const agregarSiFalta = (nombreRaw: string, tipo: TipoCategoriaArbol) => {
    const limpio = limpiarEmojiInicio(nombreRaw);
    if (!limpio) return;
    const norm = normalizarTexto(limpio);
    const existe = lista.some(
      (c) => c.id_padre === null && c.tipo === tipo && normalizarTexto(limpiarEmojiInicio(c.nombre)) === norm
    );
    if (!existe) {
      lista.push({
        id: `cat-custom-${tipo}-${norm.replace(/\s+/g, "-")}`,
        nombre: nombreRaw.trim(),
        tipo,
        id_padre: null,
        archivada: false,
      });
    }
  };

  categoriasGastoPlanas.forEach((n) => agregarSiFalta(n, "gasto"));
  categoriasIngresoPlanas.forEach((n) => agregarSiFalta(n, "ingreso"));

  // Detectar hermanas duplicadas tras sincronización
  const conteo = new Map<string, number>();
  for (const c of lista) {
    if (c.archivada) continue;
    const key = `${c.tipo}::${c.id_padre || "root"}::${normalizarTexto(limpiarEmojiInicio(c.nombre))}`;
    conteo.set(key, (conteo.get(key) || 0) + 1);
  }
  const resultado = lista.map((c) => {
    const key = `${c.tipo}::${c.id_padre || "root"}::${normalizarTexto(limpiarEmojiInicio(c.nombre))}`;
    return {
      ...c,
      hermana_duplicada: !c.archivada && (conteo.get(key) || 0) > 1,
    };
  });

  if (typeof window !== "undefined") {
    localStorage.setItem(STORAGE_KEY_CATS_ARBOL, JSON.stringify(resultado));
  }
  return resultado;
}

function guardarCategoriasLocales(lista: CategoriaNodo[]): void {
  if (typeof window === "undefined") return;
  localStorage.setItem(STORAGE_KEY_CATS_ARBOL, JSON.stringify(lista));
}

function leerPresupuestosLocales(): PresupuestoMensualItem[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = localStorage.getItem(STORAGE_KEY_PRESUPUESTOS);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

function guardarPresupuestosLocales(lista: PresupuestoMensualItem[]): void {
  if (typeof window === "undefined") return;
  localStorage.setItem(STORAGE_KEY_PRESUPUESTOS, JSON.stringify(lista));
}

// =========================================================================
// Categorías y Subcategorías (2 niveles)
// =========================================================================

function aplanarArbolCategoriasTauri(res: any): CategoriaNodo[] {
  if (Array.isArray(res)) return res;
  if (res && Array.isArray(res.categorias)) {
    const plano: CategoriaNodo[] = [];
    for (const raiz of res.categorias) {
      plano.push({
        id: raiz.id,
        nombre: raiz.nombre,
        tipo: String(raiz.tipo || "gasto").toLowerCase() as TipoCategoriaArbol,
        id_padre: raiz.id_padre ?? null,
        archivada: Boolean(raiz.archivada_efectiva ?? raiz.archivada),
        de_fabrica: Boolean(raiz.de_fabrica),
        hermana_duplicada: Boolean(raiz.en_conflicto_duplicado ?? raiz.hermana_duplicada),
      });
      if (Array.isArray(raiz.subcategorias)) {
        for (const sub of raiz.subcategorias) {
          plano.push({
            id: sub.id,
            nombre: sub.nombre,
            tipo: String(sub.tipo || raiz.tipo || "gasto").toLowerCase() as TipoCategoriaArbol,
            id_padre: sub.id_padre ?? raiz.id,
            archivada: Boolean(sub.archivada_efectiva ?? sub.archivada),
            de_fabrica: Boolean(sub.de_fabrica),
            hermana_duplicada: Boolean(sub.en_conflicto_duplicado ?? sub.hermana_duplicada),
          });
        }
      }
    }
    return plano;
  }
  return [];
}

export async function listarCategoriasArbol(
  categoriasGastoPlanas: string[] = [],
  categoriasIngresoPlanas: string[] = []
): Promise<CategoriaNodo[]> {
  if (enTauri()) {
    const respuesta = await invoke<any>(
      "listar_categorias_arbol"
    );

    return aplanarArbolCategoriasTauri(respuesta);
  }

  return leerCategoriasLocales(
    categoriasGastoPlanas,
    categoriasIngresoPlanas
  );
}

export function formatearRutaCategoria(idCategoria: string, arbol: CategoriaNodo[]): string {
  const cat = arbol.find((c) => c.id === idCategoria);
  if (!cat) return idCategoria;
  if (!cat.id_padre) return cat.nombre;
  const padre = arbol.find((c) => c.id === cat.id_padre);
  return padre ? `${padre.nombre} › ${cat.nombre}` : cat.nombre;
}

export async function crearCategoriaOSubcategoria(entrada: {
  nombre: string;
  tipo: TipoCategoriaArbol;
  id_padre?: string | null;
}): Promise<CategoriaNodo> {
  const nombreLimpio = entrada.nombre.trim();
  if (!nombreLimpio) {
    throw new Error("El nombre de la categoría no puede estar vacío.");
  }

  if (enTauri()) {
    try {
      if (entrada.id_padre) {
        // Subcategoría: hereda el tipo de la categoría padre.
        return await invoke<CategoriaNodo>("crear_subcategoria", {
          entrada: {
            nombre: nombreLimpio,
            id_padre: entrada.id_padre,
          },
        });
      }

      // Categoría principal.
      return await invoke<CategoriaNodo>("crear_categoria", {
        entrada: {
          nombre: nombreLimpio,
          tipo: entrada.tipo,
        },
      });
    } catch (e) {
      throw new Error(extraerMensajeErrorTauri(e));
    }
  }


  const lista = leerCategoriasLocales();
  let tipoFinal = entrada.tipo;
  const idPadre = entrada.id_padre || null;

  if (idPadre) {
    const padre = lista.find((c) => c.id === idPadre);
    if (!padre) {
      throw new Error("La categoría principal seleccionada no existe.");
    }
    if (padre.id_padre !== null) {
      throw new Error("No se pueden crear subcategorías dentro de otra subcategoría (máximo 2 niveles).");
    }
    if (padre.archivada) {
      throw new Error("No se pueden crear subcategorías en una categoría archivada.");
    }
    tipoFinal = padre.tipo;
  }

  const normNuevo = normalizarTexto(limpiarEmojiInicio(nombreLimpio));
  const duplicada = lista.some(
    (c) =>
      !c.archivada &&
      c.tipo === tipoFinal &&
      c.id_padre === idPadre &&
      normalizarTexto(limpiarEmojiInicio(c.nombre)) === normNuevo
  );
  if (duplicada) {
    throw new Error("Ya existe una categoría hermana con ese mismo nombre.");
  }

  const nueva: CategoriaNodo = {
    id: `cat-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    nombre: nombreLimpio,
    tipo: tipoFinal,
    id_padre: idPadre,
    archivada: false,
  };
  guardarCategoriasLocales([...lista, nueva]);
  return nueva;
}

export async function renombrarCategoria(idCategoria: string, nuevoNombre: string): Promise<CategoriaNodo> {
  const limpio = nuevoNombre.trim();
  if (!limpio) {
    throw new Error("El nuevo nombre no puede estar vacío.");
  }

  if (enTauri()) {
    try {
      return await invoke<CategoriaNodo>("renombrar_categoria", {
        idCategoria,
        nuevoNombre: limpio,
      });
    } catch (e: any) {
      throw new Error(extraerMensajeErrorTauri(e));
    }
  }

  const lista = leerCategoriasLocales();
  const actual = lista.find((c) => c.id === idCategoria);
  if (!actual) throw new Error("Categoría no encontrada.");

  const normNuevo = normalizarTexto(limpiarEmojiInicio(limpio));
  const duplicada = lista.some(
    (c) =>
      c.id !== idCategoria &&
      !c.archivada &&
      c.tipo === actual.tipo &&
      c.id_padre === actual.id_padre &&
      normalizarTexto(limpiarEmojiInicio(c.nombre)) === normNuevo
  );
  if (duplicada) {
    throw new Error("Ya existe una categoría hermana con ese nombre.");
  }

  const actualizada = { ...actual, nombre: limpio };
  guardarCategoriasLocales(lista.map((c) => (c.id === idCategoria ? actualizada : c)));
  return actualizada;
}

export async function archivarCategoria(idCategoria: string): Promise<void> {
  if (enTauri()) {
    try {
      await invoke("archivar_categoria", { idCategoria });
      return;
    } catch (e: any) {
      throw new Error(extraerMensajeErrorTauri(e));
    }
  }

  const lista = leerCategoriasLocales();
  const actualizada = lista.map((c) =>
    c.id === idCategoria || c.id_padre === idCategoria ? { ...c, archivada: true } : c
  );
  guardarCategoriasLocales(actualizada);
}

export async function eliminarCategoria(
  idCategoria: string,
  movimientosTodos: MovimientoItem[]
): Promise<void> {
  if (enTauri()) {
    try {
      await invoke("eliminar_categoria", { idCategoria });
      return;
    } catch (e: any) {
      throw new Error(extraerMensajeErrorTauri(e));
    }
  }

  const lista = leerCategoriasLocales();
  const cat = lista.find((c) => c.id === idCategoria);
  if (!cat) throw new Error("Categoría no encontrada.");
  if (cat.de_fabrica) {
    throw new Error("Las categorías iniciales no se pueden eliminar; puedes archivarla si no deseas usarla.");
  }

  const idsAfectados = new Set<string>([
    idCategoria,
    ...lista.filter((c) => c.id_padre === idCategoria).map((c) => c.id),
  ]);
  const nombresAfectados = new Set<string>(
    lista
      .filter((c) => idsAfectados.has(c.id))
      .flatMap((c) => [
        normalizarTexto(limpiarEmojiInicio(c.nombre)),
        normalizarTexto(formatearRutaCategoria(c.id, lista)),
      ])
  );

  const tieneMovs = movimientosTodos.some((m) => {
    const catStr = typeof m.categoria === "string" ? m.categoria : "";
    return (
      idsAfectados.has(catStr) ||
      nombresAfectados.has(normalizarTexto(limpiarEmojiInicio(catStr)))
    );
  });

  const tienePresupuesto = leerPresupuestosLocales().some((p) => idsAfectados.has(p.id_categoria));

  if (tieneMovs || tienePresupuesto) {
    throw new Error(
      "Esta categoría ya tiene movimientos o un presupuesto asociado y no se puede eliminar. Puedes archivarla para conservar tu historial."
    );
  }

  guardarCategoriasLocales(lista.filter((c) => !idsAfectados.has(c.id)));
}

// =========================================================================
// Presupuestos Mensuales y Valoración con Tasa de la Fecha del Gasto
// =========================================================================

function resolverTasaEnFecha(
  origen: string,
  destino: string,
  fecha: string,
  tasas: TasaCambioItem[]
): number | null {
  if (origen === destino) return 1;
  const activas = tasas.filter((t) => !t.eliminada && t.fecha_vigencia <= fecha);

  const directas = activas
    .filter((t) => t.origen === origen && t.destino === destino)
    .sort((a, b) => b.fecha_vigencia.localeCompare(a.fecha_vigencia));
  if (directas.length > 0 && directas[0].valor > 0) {
    return directas[0].valor;
  }

  const inversas = activas
    .filter((t) => t.origen === destino && t.destino === origen)
    .sort((a, b) => b.fecha_vigencia.localeCompare(a.fecha_vigencia));
  if (inversas.length > 0 && inversas[0].valor > 0) {
    return 1 / inversas[0].valor;
  }

  return null;
}

export async function definirPresupuestoMensual(entrada: {
  id_categoria: string;
  monto_limite: number;
  moneda_base: string;
  umbral_porcentaje: number;
  mes_inicio?: string;
}): Promise<PresupuestoMensualItem> {
  if (isNaN(entrada.monto_limite) || entrada.monto_limite <= 0) {
    throw new Error("El límite mensual debe ser un monto mayor a cero.");
  }
  if (
    !Number.isInteger(entrada.umbral_porcentaje) ||
    entrada.umbral_porcentaje < 1 ||
    entrada.umbral_porcentaje > 99
  ) {
    throw new Error("El umbral de aviso debe estar entre 1% y 99%.");
  }

  const mesInicio = entrada.mes_inicio || obtenerMesActualISO();

  if (enTauri()) {
    try {
      const presupuesto = await invoke<PresupuestoRust>("definir_presupuesto", {
        entrada: {
          id_categoria: entrada.id_categoria,
          monto_limite: entrada.monto_limite.toFixed(2),
          umbral_porcentaje: entrada.umbral_porcentaje,
          mes_inicio: mesInicio,
        },
      });

      return {
        id: `${presupuesto.id_categoria}:${presupuesto.mes_inicio}`,
        id_categoria: presupuesto.id_categoria,
        monto_limite: Number(presupuesto.monto_limite.cantidad),
        moneda_base: presupuesto.monto_limite.moneda,
        umbral_porcentaje: presupuesto.umbral_porcentaje,
        mes_inicio: presupuesto.mes_inicio.slice(0, 7),
        mes_fin: null,
      };
    } catch (e: any) {
      throw new Error(extraerMensajeErrorTauri(e));
    }
  }

  const arbol = leerCategoriasLocales();
  const cat = arbol.find((c) => c.id === entrada.id_categoria);
  if (!cat) {
    throw new Error("Selecciona una categoría válida.");
  }
  if (cat.tipo !== "gasto") {
    throw new Error("Solo se pueden definir presupuestos sobre categorías o subcategorías de gasto.");
  }
  if (cat.archivada) {
    throw new Error("No se puede definir un presupuesto sobre una categoría archivada.");
  }

  const lista = leerPresupuestosLocales().map((p) => {
    if (p.id_categoria === entrada.id_categoria && (!p.mes_fin || p.mes_fin > mesInicio)) {
      return { ...p, mes_fin: mesInicio };
    }
    return p;
  });

  // Eliminar si quedó uno cuyo mes_inicio == mes_fin
  const filtrada = lista.filter((p) => !p.mes_fin || p.mes_fin > p.mes_inicio);

  const nuevo: PresupuestoMensualItem = {
    id: `pre-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    id_categoria: entrada.id_categoria,
    monto_limite: Math.round(entrada.monto_limite * 100) / 100,
    moneda_base: entrada.moneda_base,
    umbral_porcentaje: entrada.umbral_porcentaje,
    mes_inicio: mesInicio,
    mes_fin: null,
  };

  guardarPresupuestosLocales([...filtrada, nuevo]);
  return nuevo;
}

export async function quitarPresupuestoMensual(idCategoria: string, mesDesde?: string): Promise<void> {
  const mes = mesDesde || obtenerMesActualISO();
  if (enTauri()) {
    try {
      await invoke("quitar_presupuesto", {
        idCategoria,
        mesDesde: mes,
      });
      return;
    } catch (e) {
      throw new Error(extraerMensajeErrorTauri(e));
    }
  }

  const lista = leerPresupuestosLocales()
    .map((p) => {
      if (p.id_categoria === idCategoria && (!p.mes_fin || p.mes_fin > mes)) {
        return { ...p, mes_fin: mes };
      }
      return p;
    })
    .filter((p) => !p.mes_fin || p.mes_fin > p.mes_inicio);
  guardarPresupuestosLocales(lista);
}

function obtenerCategoriaDeMovimiento(mov: MovimientoItem, arbol: CategoriaNodo[]): CategoriaNodo | null {
  if (mov.es_gasto_grupo) {
    const otros = arbol.find((c) => c.id === "cat-otros-gastos") || arbol.find((c) => normalizarTexto(c.nombre) === "otros gastos");
    return otros || null;
  }
  const catRaw = typeof mov.categoria === "string" ? mov.categoria.trim() : "";
  if (!catRaw) return null;

  // Coincidencia directa por ID
  const porId = arbol.find((c) => c.id === catRaw);
  if (porId) return porId;

  // Coincidencia por ruta "Padre › Hija"
  const normRaw = normalizarTexto(limpiarEmojiInicio(catRaw));
  const porRuta = arbol.find((c) => normalizarTexto(formatearRutaCategoria(c.id, arbol)) === normRaw);
  if (porRuta) return porRuta;

  // Coincidencia por nombre simple (priorizando categoría raíz)
  const porNombreRaiz = arbol.find(
    (c) => c.id_padre === null && normalizarTexto(limpiarEmojiInicio(c.nombre)) === normRaw
  );
  if (porNombreRaiz) return porNombreRaiz;

  return arbol.find((c) => normalizarTexto(limpiarEmojiInicio(c.nombre)) === normRaw) || null;
}

function calcularMontoEfectivoGasto(mov: MovimientoItem, todosMovsCuenta: MovimientoItem[]): number {
  if (mov.tipo !== "gasto") return 0;
  // Aplicar ajustes referenciados a este movimiento (los ajustes sobre gastos restan del gasto si son positivos)
  const ajustes = todosMovsCuenta.filter(
    (a) => a.tipo === "ajuste" && a.id_movimiento_referenciado === mov.id
  );
  let montoEfectivo = mov.monto_num;
  for (const adj of ajustes) {
    // Si el formato del ajuste empieza con "+", restituye dinero al saldo (reduce el gasto)
    const esPositivo = !adj.monto_formateado.trim().startsWith("-") && !adj.monto_formateado.trim().startsWith("−");
    montoEfectivo += esPositivo ? -adj.monto_num : adj.monto_num;
  }
  return Math.max(0, montoEfectivo);
}

export function calcularAvancesPresupuestosMes(params: {
  mes: string; // YYYY-MM
  monedaBase: string;
  cuentas: CuentaItem[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
  arbol: CategoriaNodo[];
}): AvancePresupuestoItem[] {
  const { mes, monedaBase, cuentas, movimientosPorCuenta, tasas, arbol } = params;
  const presupuestosActivos = leerPresupuestosLocales().filter(
    (p) => p.mes_inicio <= mes && (!p.mes_fin || mes < p.mes_fin)
  );

  const cuentasMap = new Map(cuentas.map((c) => [c.id, c]));

  return presupuestosActivos.map((pre) => {
    const cat = arbol.find((c) => c.id === pre.id_categoria);
    const subIds = new Set<string>([
      pre.id_categoria,
      ...arbol.filter((c) => c.id_padre === pre.id_categoria).map((c) => c.id),
    ]);

    const monedaObjetivo = pre.moneda_base || monedaBase;
    let acumulado = 0;
    let tasaFaltante: { origen: string; destino: string; fecha: string } | null = null;

    for (const [cid, movs] of Object.entries(movimientosPorCuenta)) {
      const cuenta = cuentasMap.get(cid);
      if (!cuenta) continue;
      for (const mov of movs) {
        if (mov.tipo !== "gasto") continue;
        if (!mov.fecha.startsWith(mes)) continue;
        const catMov = obtenerCategoriaDeMovimiento(mov, arbol);
        if (!catMov || !subIds.has(catMov.id)) continue;

        const montoEfectivo = calcularMontoEfectivoGasto(mov, movs);
        if (montoEfectivo <= 0) continue;

        const tasa = resolverTasaEnFecha(cuenta.moneda, monedaObjetivo, mov.fecha, tasas);
        if (tasa === null) {
          tasaFaltante = { origen: cuenta.moneda, destino: monedaObjetivo, fecha: mov.fecha };
          break;
        }
        acumulado += montoEfectivo * tasa;
      }
      if (tasaFaltante) break;
    }

    const ruta = formatearRutaCategoria(pre.id_categoria, arbol);

    if (tasaFaltante) {
      return {
        presupuesto: pre,
        categoria_nombre: cat?.nombre || pre.id_categoria,
        categoria_ruta: ruta,
        gastado: null,
        porcentaje_redondeado: null,
        estado: "tasa_faltante",
        monto_excedido: 0,
        tasa_faltante: tasaFaltante,
      };
    }

    const gastadoRedondeado = Math.round(acumulado * 100) / 100;
    const limite = pre.monto_limite;
    const umbralMonto = (limite * pre.umbral_porcentaje) / 100;
    const porcentajeRedondeado = Math.round((acumulado / limite) * 100);

    let estado: EstadoPresupuesto = "en_orden";
    let montoExcedido = 0;
    if (acumulado > limite) {
      estado = "excedido";
      montoExcedido = Math.round((acumulado - limite) * 100) / 100;
    } else if (acumulado >= umbralMonto) {
      estado = "cerca_del_limite";
    }

    return {
      presupuesto: pre,
      categoria_nombre: cat?.nombre || pre.id_categoria,
      categoria_ruta: ruta,
      gastado: gastadoRedondeado,
      porcentaje_redondeado: porcentajeRedondeado,
      estado,
      monto_excedido: montoExcedido,
      tasa_faltante: null,
    };
  });
}

export function evaluarAvisosCrucePresupuesto(params: {
  mes: string;
  monedaBase: string;
  cuentas: CuentaItem[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
  arbol: CategoriaNodo[];
}): AvisoCrucePresupuesto[] {
  const avances = calcularAvancesPresupuestosMes(params);
  let emitidos: Record<string, string[]> = {};
  if (typeof window !== "undefined") {
    try {
      emitidos = JSON.parse(localStorage.getItem(STORAGE_KEY_AVISOS_EMITIDOS) || "{}");
    } catch {}
  }

  const nuevosAvisos: AvisoCrucePresupuesto[] = [];
  for (const av of avances) {
    if (av.estado !== "cerca_del_limite" && av.estado !== "excedido") continue;
    const clave = `${params.mes}::${av.presupuesto.id_categoria}`;
    const yaEmitidos = emitidos[clave] || [];
    if (!yaEmitidos.includes(av.estado)) {
      yaEmitidos.push(av.estado);
      emitidos[clave] = yaEmitidos;
      nuevosAvisos.push({
        categoria_ruta: av.categoria_ruta,
        estado: av.estado,
        porcentaje: av.porcentaje_redondeado ?? 0,
        gastado: av.gastado ?? 0,
        limite: av.presupuesto.monto_limite,
        monto_excedido: av.monto_excedido,
        moneda: av.presupuesto.moneda_base || params.monedaBase,
      });
    }
  }

  if (typeof window !== "undefined" && nuevosAvisos.length > 0) {
    localStorage.setItem(STORAGE_KEY_AVISOS_EMITIDOS, JSON.stringify(emitidos));
  }
  return nuevosAvisos;
}

// =========================================================================
// Informe de Gasto por Categoría
// =========================================================================

export function consultarInformeGastoPorCategoria(params: {
  fechaDesde: string;
  fechaHasta: string;
  idCuentaFiltro?: string;
  monedaBase: string;
  cuentas: CuentaItem[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
  arbol: CategoriaNodo[];
}): FilaInformeCategoria[] {
  const { fechaDesde, fechaHasta, idCuentaFiltro, monedaBase, cuentas, movimientosPorCuenta, tasas, arbol } = params;
  const cuentasMap = new Map(cuentas.map((c) => [c.id, c]));
  const mesRef = fechaHasta.slice(0, 7);
  const avances = calcularAvancesPresupuestosMes({
    mes: mesRef,
    monedaBase,
    cuentas,
    movimientosPorCuenta,
    tasas,
    arbol,
  });
  const avancePorCat = new Map(avances.map((a) => [a.presupuesto.id_categoria, a]));

  const totalesPorCat = new Map<string, number>();
  const tasaFaltantePorRaiz = new Map<string, { origen: string; destino: string; fecha: string }>();

  for (const [cid, movs] of Object.entries(movimientosPorCuenta)) {
    if (idCuentaFiltro && cid !== idCuentaFiltro) continue;
    const cuenta = cuentasMap.get(cid);
    if (!cuenta) continue;

    for (const mov of movs) {
      if (mov.tipo !== "gasto") continue;
      if (mov.fecha < fechaDesde || mov.fecha > fechaHasta) continue;
      const montoEfectivo = calcularMontoEfectivoGasto(mov, movs);
      if (montoEfectivo <= 0) continue;

      const catMov = obtenerCategoriaDeMovimiento(mov, arbol);
      const catId = catMov?.id || "cat-otros-gastos";
      const raizId = catMov?.id_padre || catId;

      const tasa = resolverTasaEnFecha(cuenta.moneda, monedaBase, mov.fecha, tasas);
      if (tasa === null) {
        if (!tasaFaltantePorRaiz.has(raizId)) {
          tasaFaltantePorRaiz.set(raizId, { origen: cuenta.moneda, destino: monedaBase, fecha: mov.fecha });
        }
        continue;
      }

      totalesPorCat.set(catId, (totalesPorCat.get(catId) || 0) + montoEfectivo * tasa);
    }
  }

  const raicesGasto = arbol.filter((c) => c.tipo === "gasto" && c.id_padre === null);
  const filas: FilaInformeCategoria[] = [];

  for (const raiz of raicesGasto) {
    const subs = arbol.filter((c) => c.id_padre === raiz.id);
    const subDesglose: DesgloseSubcategoriaInforme[] = subs
      .map((s) => ({
        id_categoria: s.id,
        nombre: s.nombre,
        archivada: s.archivada,
        total: Math.round((totalesPorCat.get(s.id) || 0) * 100) / 100,
      }))
      .filter((s) => s.total > 0);

    const directo = totalesPorCat.get(raiz.id) || 0;
    const sumaSubs = subDesglose.reduce((acc, s) => acc + s.total, 0);
    const totalRaiz = Math.round((directo + sumaSubs) * 100) / 100;
    const tasaFalt = tasaFaltantePorRaiz.get(raiz.id) || null;
    const av = avancePorCat.get(raiz.id);

    // Mostrar si tuvo gastos en el rango, tiene tasa faltante o tiene presupuesto activo (y si está archivada, solo si tuvo gastos)
    if (raiz.archivada && totalRaiz <= 0 && !tasaFalt) continue;
    if (!raiz.archivada && totalRaiz <= 0 && !tasaFalt && !av) continue;

    filas.push({
      id_categoria: raiz.id,
      nombre: raiz.nombre,
      archivada: raiz.archivada,
      total: tasaFalt ? null : totalRaiz,
      subcategorias: subDesglose,
      limite: av ? av.presupuesto.monto_limite : null,
      moneda_limite: av ? av.presupuesto.moneda_base : null,
      estado_presupuesto: av ? av.estado : null,
      porcentaje_presupuesto: av ? av.porcentaje_redondeado : null,
      tasa_faltante: tasaFalt,
    });
  }

  return filas.sort((a, b) => (b.total ?? 0) - (a.total ?? 0));
}

// =========================================================================
// Sugerencia Automática Determinista de Categoría
// =========================================================================

export async function sugerirCategoriaLocal(
  textoCompra: string,
  movimientosPorCuenta: Record<string, MovimientoItem[]>,
  arbol: CategoriaNodo[]
): Promise<SugerenciaCategoriaResultado | null> {
  const norm = normalizarTexto(textoCompra);
  if (!norm) return null;

  if (enTauri()) {
    try {
      const res = await invoke<any>("sugerir_categoria", {
        texto: textoCompra,
      });
      if (res && res.id_categoria) {
        return {
          id_categoria: res.id_categoria,
          nombre_categoria: res.nombre_categoria || res.id_categoria,
          nombre_completo:
            res.nombre_completo ||
            res.ruta_categoria ||
            formatearRutaCategoria(res.id_categoria, arbol),
          motivo: res.motivo || "sugerencia automática",
        };
      }
    } catch {}
  }

  const activas = arbol.filter((c) => c.tipo === "gasto" && !c.archivada);
  const activasIds = new Set(activas.map((c) => c.id));

  // Recolectar gastos manuales (sin partes de grupo) ordenados del más reciente al más antiguo
  const gastosManuales: Array<{ mov: MovimientoItem; cat: CategoriaNodo; normNota: string }> = [];
  for (const movs of Object.values(movimientosPorCuenta)) {
    for (const mov of movs) {
      if (mov.tipo !== "gasto" || mov.es_gasto_grupo) continue;
      const notaNorm = normalizarTexto(mov.nota || "");
      if (!notaNorm) continue;
      const cat = obtenerCategoriaDeMovimiento(mov, arbol);
      if (!cat || !activasIds.has(cat.id)) continue;
      gastosManuales.push({ mov, cat, normNota: notaNorm });
    }
  }
  gastosManuales.sort((a, b) => b.mov.fecha.localeCompare(a.mov.fecha));

  // Paso 2: Historial — coincidencia exacta tras normalizar
  const exactos = gastosManuales.filter((g) => g.normNota === norm);
  if (exactos.length > 0) {
    const conteo = new Map<string, { count: number; ultimaFecha: string; notaEj: string; cat: CategoriaNodo }>();
    for (const g of exactos) {
      const prev = conteo.get(g.cat.id);
      if (!prev) {
        conteo.set(g.cat.id, { count: 1, ultimaFecha: g.mov.fecha, notaEj: g.mov.nota || textoCompra, cat: g.cat });
      } else {
        prev.count += 1;
        if (g.mov.fecha > prev.ultimaFecha) {
          prev.ultimaFecha = g.mov.fecha;
          prev.notaEj = g.mov.nota || prev.notaEj;
        }
      }
    }
    const mejor = Array.from(conteo.values()).sort(
      (a, b) => b.count - a.count || b.ultimaFecha.localeCompare(a.ultimaFecha)
    )[0];
    return {
      id_categoria: mejor.cat.id,
      nombre_categoria: mejor.cat.nombre,
      nombre_completo: formatearRutaCategoria(mejor.cat.id, arbol),
      motivo: `la usaste en "${mejor.notaEj}"`,
    };
  }

  // Paso 3: Historial — palabras significativas en común (>= 3 letras)
  const palabrasEntrada = extraerPalabrasSignificativas(norm);
  if (palabrasEntrada.length > 0) {
    const setEntrada = new Set(palabrasEntrada);
    const puntaje = new Map<string, { matches: number; ultimaFecha: string; notaEj: string; cat: CategoriaNodo }>();

    for (const g of gastosManuales) {
      const palabrasG = extraerPalabrasSignificativas(g.normNota);
      const comunes = palabrasG.filter((w) => setEntrada.has(w)).length;
      if (comunes > 0) {
        const prev = puntaje.get(g.cat.id);
        if (!prev) {
          puntaje.set(g.cat.id, {
            matches: comunes,
            ultimaFecha: g.mov.fecha,
            notaEj: g.mov.nota || g.normNota,
            cat: g.cat,
          });
        } else {
          prev.matches += comunes;
          if (g.mov.fecha > prev.ultimaFecha) {
            prev.ultimaFecha = g.mov.fecha;
            prev.notaEj = g.mov.nota || prev.notaEj;
          }
        }
      }
    }

    if (puntaje.size > 0) {
      const mejor = Array.from(puntaje.values()).sort(
        (a, b) => b.matches - a.matches || b.ultimaFecha.localeCompare(a.ultimaFecha)
      )[0];
      return {
        id_categoria: mejor.cat.id,
        nombre_categoria: mejor.cat.nombre,
        nombre_completo: formatearRutaCategoria(mejor.cat.id, arbol),
        motivo: `similar a "${mejor.notaEj}"`,
      };
    }
  }

  // Paso 4: Diccionario de fábrica
  if (palabrasEntrada.length > 0) {
    for (const regla of DICCIONARIO_FABRICA) {
      const coincide = palabrasEntrada.some((w) => regla.palabras.includes(w));
      if (!coincide) continue;

      if (regla.subcategoria) {
        const sub = activas.find(
          (c) =>
            c.id_padre !== null &&
            normalizarTexto(limpiarEmojiInicio(c.nombre)) === normalizarTexto(regla.subcategoria!)
        );
        if (sub) {
          return {
            id_categoria: sub.id,
            nombre_categoria: sub.nombre,
            nombre_completo: formatearRutaCategoria(sub.id, arbol),
            motivo: "sugerencia por palabra clave",
          };
        }
      }
      const raiz = activas.find(
        (c) =>
          c.id_padre === null &&
          normalizarTexto(limpiarEmojiInicio(c.nombre)) === normalizarTexto(regla.categoria)
      );
      if (raiz) {
        return {
          id_categoria: raiz.id,
          nombre_categoria: raiz.nombre,
          nombre_completo: formatearRutaCategoria(raiz.id, arbol),
          motivo: "sugerencia por palabra clave",
        };
      }
    }
  }

  // Paso 5: Sin sugerencia (no adivinar "Otros gastos")
  return null;
}

// =========================================================================
// Categoría por Defecto para Partes de Grupo (Entrega 7 + 9)
// =========================================================================

export function obtenerCategoriaGrupoLocal(grupoId: string): string {
  if (typeof window === "undefined") return "cat-otros-gastos";
  try {
    const mapa = JSON.parse(localStorage.getItem(STORAGE_KEY_CATEGORIA_GRUPO) || "{}");
    return mapa[grupoId] || "cat-otros-gastos";
  } catch {
    return "cat-otros-gastos";
  }
}

export async function elegirCategoriaGrupo(grupoId: string, idCategoria: string): Promise<void> {
  if (enTauri()) {
    try {
      await invoke("elegir_categoria_grupo", { grupoId, idCategoria });
    } catch {}
  }
  if (typeof window !== "undefined") {
    try {
      const mapa = JSON.parse(localStorage.getItem(STORAGE_KEY_CATEGORIA_GRUPO) || "{}");
      mapa[grupoId] = idCategoria;
      localStorage.setItem(STORAGE_KEY_CATEGORIA_GRUPO, JSON.stringify(mapa));
    } catch {}
  }
}

export async function consultarAvancesPresupuestosTauri(
  mes: string,
  arbol: CategoriaNodo[]
): Promise<AvancePresupuestoItem[]> {
  const resumenes = await invoke<ResumenPresupuestoRust[]>(
    "consultar_presupuestos_mes",
    {
      entrada: { mes },
    }
  );

  return resumenes.map((r) => {
    const categoria = arbol.find(
      (c) => c.id === r.id_categoria
    );

    const tasa = r.tasas_faltantes[0];

    const presupuesto: PresupuestoMensualItem = {
      id: `${r.id_categoria}:${r.mes_inicio}`,
      id_categoria: r.id_categoria,
      monto_limite: Number(r.monto_limite),
      moneda_base: r.moneda_base,
      umbral_porcentaje: r.umbral_porcentaje,
      mes_inicio: r.mes_inicio.slice(0, 7),
      mes_fin: null,
    };

    let estado: EstadoPresupuesto;

    if (r.tasas_faltantes.length > 0) {
      estado = "tasa_faltante";
    } else {
      estado = r.estado?.estado ?? "en_orden";
    }

    return {
      presupuesto,
      categoria_nombre: r.nombre_categoria,
      categoria_ruta: categoria
        ? formatearRutaCategoria(r.id_categoria, arbol)
        : r.nombre_categoria,
      gastado:
        r.gastado === null ? null : Number(r.gastado),
      porcentaje_redondeado: r.porcentaje_consumido,
      estado,
      monto_excedido:
        r.estado?.estado === "excedido"
          ? Number(r.estado.monto_excedido.cantidad)
          : 0,
      tasa_faltante: tasa
        ? {
            origen: tasa.moneda_origen,
            destino: tasa.moneda_destino,
            fecha: tasa.fecha,
          }
        : null,
    };
  });
}

interface InformeGastoRust {
  fecha_inicio: string;
  fecha_fin: string;
  moneda_base: string;
  total_general: string | number | null;
  tasas_faltantes: Array<{
    moneda_origen: string;
    moneda_destino: string;
    fecha: string;
    mensaje: string;
  }>;
  categorias: Array<{
    id_categoria: string;
    nombre: string;
    archivada: boolean;
    total: string | number | null;
    presupuesto_limite: string | number | null;
    presupuesto_moneda: string | null;
    estado_presupuesto: {
      estado: EstadoPresupuesto;
    } | null;
    porcentaje_consumido: number | null;
    tasas_faltantes: InformeGastoRust["tasas_faltantes"];
    subcategorias: Array<{
      id_categoria: string;
      nombre: string;
      archivada: boolean;
      total: string | number | null;
      tasas_faltantes: InformeGastoRust["tasas_faltantes"];
    }>;
  }>;
}

export async function consultarInformeGastoTauri(params: {
  fechaDesde: string;
  fechaHasta: string;
  idCuentaFiltro?: string;
}): Promise<{
  filas: FilaInformeCategoria[];
  total: number | null;
}> {
  const informe = await invoke<InformeGastoRust>(
    "consultar_gasto_por_categoria",
    {
      entrada: {
        fecha_inicio: params.fechaDesde,
        fecha_fin: params.fechaHasta,
        id_cuenta: params.idCuentaFiltro || null,
      },
    }
  );

  const filas: FilaInformeCategoria[] = informe.categorias.map((cat) => {
    const tasa = cat.tasas_faltantes[0];

    return {
      id_categoria: cat.id_categoria,
      nombre: cat.nombre,
      archivada: cat.archivada,
      total: cat.total === null ? null : Number(cat.total),
      subcategorias: cat.subcategorias.map((sub) => ({
        id_categoria: sub.id_categoria,
        nombre: sub.nombre,
        archivada: sub.archivada,
        total: sub.total === null ? 0 : Number(sub.total),
      })),
      limite:
        cat.presupuesto_limite === null
          ? null
          : Number(cat.presupuesto_limite),
      moneda_limite: cat.presupuesto_moneda,
      estado_presupuesto: tasa
        ? "tasa_faltante"
        : cat.estado_presupuesto?.estado ?? null,
      porcentaje_presupuesto: cat.porcentaje_consumido,
      tasa_faltante: tasa
        ? {
            origen: tasa.moneda_origen,
            destino: tasa.moneda_destino,
            fecha: tasa.fecha,
          }
        : null,
    };
  });

  return {
    filas,
    total:
      informe.total_general === null
        ? null
        : Number(informe.total_general),
  };
}