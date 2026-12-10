"use client";

import { invoke } from "./tauriInvoke";
import { CuentaItem } from "../views/cuentas/ListaCuentas";
import { MovimientoItem } from "../components/modals/ModalCorregirMovimiento";
import { TasaCambioItem } from "../types/tasas";

const enTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface TasaFaltanteInforme {
  moneda_origen: string;
  moneda_destino: string;
  fecha: string;
  mensaje?: string;
}

export interface PuntoEvolucionPatrimonio {
  mes: string; // YYYY-MM
  fecha_cierre: string; // YYYY-MM-DD
  total: number | null;
  moneda_base: string;
  tasas_faltantes: TasaFaltanteInforme[];
}

export interface CuentaComposicionPatrimonio {
  id: string;
  nombre: string;
  moneda_original: string;
  saldo_original: number;
  valor_base: number | null;
  tasas_faltantes: TasaFaltanteInforme[];
}

export interface MonedaComposicionPatrimonio {
  moneda: string;
  valor_base: number | null;
  tasas_faltantes: TasaFaltanteInforme[];
}

export interface EvolucionPatrimonioResultado {
  moneda_base: string;
  puntos: PuntoEvolucionPatrimonio[];
  composicion_por_cuenta?: CuentaComposicionPatrimonio[];
  composicion_por_moneda?: MonedaComposicionPatrimonio[];
}

export interface PuntoEvolucionMensual {
  mes: string; // YYYY-MM
  ingresos: number | null;
  gastos: number | null;
  neto: number | null;
  moneda_base: string;
  tasas_faltantes: TasaFaltanteInforme[];
}

export interface EvolucionMensualResultado {
  moneda_base: string;
  puntos: PuntoEvolucionMensual[];
}

export interface InfoVersionApp {
  version: string;
  nombre: string;
  licencia: string;
}

const VERSION_FALLBACK = "1.0.0";

export async function obtenerVersionApp(): Promise<InfoVersionApp> {
  if (enTauri()) {
    try {
      const version = await invoke<string>("obtener_version_app");
      if (typeof version === "string" && version.trim()) {
        return {
          version: version.trim(),
          nombre: "Cuentas Claras",
          licencia: "Apache-2.0",
        };
      }
    } catch {}
  }
  return {
    version: VERSION_FALLBACK,
    nombre: "Cuentas Claras",
    licencia: "Apache-2.0",
  };
}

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
  if (directas.length > 0 && directas[0].valor > 0) return directas[0].valor;

  const inversas = activas
    .filter((t) => t.origen === destino && t.destino === origen)
    .sort((a, b) => b.fecha_vigencia.localeCompare(a.fecha_vigencia));
  if (inversas.length > 0 && inversas[0].valor > 0) return 1 / inversas[0].valor;

  return null;
}

function listarMesesEntre(desdeYYYYMM: string, hastaYYYYMM: string): string[] {
  const [y1, m1] = desdeYYYYMM.split("-").map(Number);
  const [y2, m2] = hastaYYYYMM.split("-").map(Number);
  if (!y1 || !m1 || !y2 || !m2) return [];

  const meses: string[] = [];
  let y = y1;
  let m = m1;
  while (y < y2 || (y === y2 && m <= m2)) {
    meses.push(`${y}-${String(m).padStart(2, "0")}`);
    m += 1;
    if (m > 12) {
      m = 1;
      y += 1;
    }
    if (meses.length > 120) break;
  }
  return meses;
}

function ultimoDiaDelMes(mesYYYYMM: string): string {
  const [y, m] = mesYYYYMM.split("-").map(Number);
  const ultimo = new Date(y, m, 0).getDate();
  return `${y}-${String(m).padStart(2, "0")}-${String(ultimo).padStart(2, "0")}`;
}

function fechaCierreDelMes(mesYYYYMM: string): string {
  const hoy = new Date();
  const mesActual = `${hoy.getFullYear()}-${String(hoy.getMonth() + 1).padStart(2, "0")}`;
  if (mesYYYYMM !== mesActual) return ultimoDiaDelMes(mesYYYYMM);

  return `${mesActual}-${String(hoy.getDate()).padStart(2, "0")}`;
}

type DecimalIPC = number | string | null;

function convertirDecimalIPC(valor: DecimalIPC): number | null {
  if (valor === null) return null;
  const numero = Number(valor);
  if (!Number.isFinite(numero)) {
    throw new Error("El informe recibió un valor decimal no válido desde Rust.");
  }
  return numero;
}

function decimalIPCRequerido(valor: DecimalIPC): number {
  const numero = convertirDecimalIPC(valor);
  if (numero === null) {
    throw new Error("El informe recibió un valor decimal obligatorio vacío desde Rust.");
  }
  return numero;
}

export function obtenerRangoUltimos12Meses(): { mesInicio: string; mesFin: string } {
  const hoy = new Date();
  const finY = hoy.getFullYear();
  const finM = hoy.getMonth() + 1;
  const inicioDate = new Date(finY, finM - 12, 1);
  const iniY = inicioDate.getFullYear();
  const iniM = inicioDate.getMonth() + 1;
  return {
    mesInicio: `${iniY}-${String(iniM).padStart(2, "0")}`,
    mesFin: `${finY}-${String(finM).padStart(2, "0")}`,
  };
}

export function formatearMesCorto(mesYYYYMM: string): string {
  const NOMBRES = ["Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic"];
  const [y, m] = mesYYYYMM.split("-").map(Number);
  if (!y || !m || m < 1 || m > 12) return mesYYYYMM;
  return `${NOMBRES[m - 1]} ${String(y).slice(2)}`;
}

/**
 * Consulta la evolución del patrimonio al cierre de cada mes (RF-INF-01).
 * La aplicación Tauri usa el cálculo Rust; el cálculo local solo sirve para la vista web.
 */
export async function consultarEvolucionPatrimonio(params: {
  mesInicio: string;
  mesFin: string;
  idCuentaFiltro?: string;
  monedaBase: string;
  cuentas: CuentaItem[];
  saldosIniciales: Record<string, number>;
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
}): Promise<EvolucionPatrimonioResultado> {
  if (enTauri()) {
    const res = await invoke<{
      moneda_base: string;
      puntos: Array<{
        mes: string;
        fecha_cierre: string;
        total: DecimalIPC;
        moneda_base: string;
        tasas_faltantes: TasaFaltanteInforme[];
      }>;
      composicion_por_cuenta: Array<{
        id: string;
        nombre: string;
        moneda_original: string;
        saldo_original: DecimalIPC;
        valor_base: DecimalIPC;
        tasas_faltantes: TasaFaltanteInforme[];
      }>;
      composicion_por_moneda: Array<{
        moneda: string;
        valor_base: DecimalIPC;
        tasas_faltantes: TasaFaltanteInforme[];
      }>;
    }>("consultar_evolucion_patrimonio", {
      entrada: {
        mes_inicio: params.mesInicio || null,
        mes_fin: params.mesFin || null,
        id_cuenta: params.idCuentaFiltro || null,
      },
    });

    return {
      moneda_base: res.moneda_base,
      puntos: res.puntos.map((p) => ({
        mes: p.mes,
        fecha_cierre: p.fecha_cierre,
        total: convertirDecimalIPC(p.total),
        moneda_base: p.moneda_base,
        tasas_faltantes: p.tasas_faltantes,
      })),
      composicion_por_cuenta: res.composicion_por_cuenta.map((cuenta) => ({
        ...cuenta,
        saldo_original: decimalIPCRequerido(cuenta.saldo_original),
        valor_base: convertirDecimalIPC(cuenta.valor_base),
      })),
      composicion_por_moneda: res.composicion_por_moneda.map((moneda) => ({
        ...moneda,
        valor_base: convertirDecimalIPC(moneda.valor_base),
      })),
    };
  }

  const meses = listarMesesEntre(params.mesInicio, params.mesFin);
  const cuentasFiltradas = params.idCuentaFiltro
    ? params.cuentas.filter((c) => c.id === params.idCuentaFiltro)
    : params.cuentas;

  const puntos: PuntoEvolucionPatrimonio[] = meses.map((mes) => {
    const fechaCierre = fechaCierreDelMes(mes);
    let total = 0;
    const faltantes: TasaFaltanteInforme[] = [];
    const vistos = new Set<string>();

    for (const cuenta of cuentasFiltradas) {
      const saldoIni = params.saldosIniciales[cuenta.id] ?? 0;
      const movs = (params.movimientosPorCuenta[cuenta.id] || []).filter(
        (m) => m.fecha <= fechaCierre
      );
      const ingresos = movs.filter((m) => m.tipo === "ingreso").reduce((s, m) => s + m.monto_num, 0);
      const gastos = movs.filter((m) => m.tipo === "gasto").reduce((s, m) => s + m.monto_num, 0);
      const ajustes = movs.filter((m) => m.tipo === "ajuste").reduce((s, m) => s + m.monto_num, 0);
      const saldo = saldoIni + ingresos - gastos + ajustes;

      if (Math.abs(saldo) < 0.000001) continue;

      const tasa = resolverTasaEnFecha(cuenta.moneda, params.monedaBase, fechaCierre, params.tasas);
      if (tasa === null) {
        const key = `${cuenta.moneda}->${params.monedaBase}@${fechaCierre}`;
        if (!vistos.has(key)) {
          vistos.add(key);
          faltantes.push({
            moneda_origen: cuenta.moneda,
            moneda_destino: params.monedaBase,
            fecha: fechaCierre,
          });
        }
      } else {
        total += saldo * tasa;
      }
    }

    return {
      mes,
      fecha_cierre: fechaCierre,
      total: faltantes.length > 0 ? null : Math.round(total * 100) / 100,
      moneda_base: params.monedaBase,
      tasas_faltantes: faltantes,
    };
  });

  return {
    moneda_base: params.monedaBase,
    puntos,
  };
}

/**
 * Consulta la evolución mensual de ingresos, gastos y resultado neto (RF-INF-03).
 * Excluye transferencias; incluye ajustes y partes de gastos de grupo; usa tasa de la fecha de cada movimiento.
 */
export async function consultarEvolucionMensual(params: {
  mesInicio: string;
  mesFin: string;
  idCuentaFiltro?: string;
  monedaBase: string;
  cuentas: CuentaItem[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
}): Promise<EvolucionMensualResultado> {
  if (enTauri()) {
    const res = await invoke<{
      moneda_base: string;
      puntos: Array<{
        mes: string;
        ingresos: DecimalIPC;
        gastos: DecimalIPC;
        neto: DecimalIPC;
        tasas_faltantes: TasaFaltanteInforme[];
      }>;
    }>("consultar_evolucion_mensual", {
      entrada: {
        mes_inicio: params.mesInicio || null,
        mes_fin: params.mesFin || null,
        id_cuenta: params.idCuentaFiltro || null,
      },
    });

    return {
      moneda_base: res.moneda_base,
      puntos: res.puntos.map((p) => ({
        mes: p.mes,
        ingresos: convertirDecimalIPC(p.ingresos),
        gastos: convertirDecimalIPC(p.gastos),
        neto: convertirDecimalIPC(p.neto),
        moneda_base: res.moneda_base,
        tasas_faltantes: p.tasas_faltantes,
      })),
    };
  }

  const meses = listarMesesEntre(params.mesInicio, params.mesFin);
  const cuentasFiltradas = params.idCuentaFiltro
    ? params.cuentas.filter((c) => c.id === params.idCuentaFiltro)
    : params.cuentas;

  const puntos: PuntoEvolucionMensual[] = meses.map((mes) => {
    let totalIngresos = 0;
    let totalGastos = 0;
    const faltantes: TasaFaltanteInforme[] = [];
    const vistos = new Set<string>();

    for (const cuenta of cuentasFiltradas) {
      const todosMovs = params.movimientosPorCuenta[cuenta.id] || [];
      const fechaCierre = fechaCierreDelMes(mes);
      const movsMes = todosMovs.filter(
        (m) => m.fecha.startsWith(mes) && m.fecha <= fechaCierre
      );

      for (const mov of movsMes) {
        if (mov.tipo !== "ingreso" && mov.tipo !== "gasto") continue;

        // Aplicar ajustes referenciados al movimiento original
        const ajustes = todosMovs.filter(
          (a) => a.tipo === "ajuste" && a.id_movimiento_referenciado === mov.id
        );
        let montoEfectivo = mov.monto_num;
        for (const adj of ajustes) {
          const esPositivo =
            !adj.monto_formateado.trim().startsWith("-") &&
            !adj.monto_formateado.trim().startsWith("−");
          if (mov.tipo === "gasto") {
            montoEfectivo += esPositivo ? -adj.monto_num : adj.monto_num;
          } else {
            montoEfectivo += esPositivo ? adj.monto_num : -adj.monto_num;
          }
        }
        montoEfectivo = Math.max(0, montoEfectivo);
        if (montoEfectivo <= 0) continue;

        const tasa = resolverTasaEnFecha(cuenta.moneda, params.monedaBase, mov.fecha, params.tasas);
        if (tasa === null) {
          const key = `${cuenta.moneda}->${params.monedaBase}@${mov.fecha}`;
          if (!vistos.has(key)) {
            vistos.add(key);
            faltantes.push({
              moneda_origen: cuenta.moneda,
              moneda_destino: params.monedaBase,
              fecha: mov.fecha,
            });
          }
        } else if (mov.tipo === "ingreso") {
          totalIngresos += montoEfectivo * tasa;
        } else {
          totalGastos += montoEfectivo * tasa;
        }
      }
    }

    if (faltantes.length > 0) {
      return {
        mes,
        ingresos: null,
        gastos: null,
        neto: null,
        moneda_base: params.monedaBase,
        tasas_faltantes: faltantes,
      };
    }

    const ing = Math.round(totalIngresos * 100) / 100;
    const gas = Math.round(totalGastos * 100) / 100;
    return {
      mes,
      ingresos: ing,
      gastos: gas,
      neto: Math.round((ing - gas) * 100) / 100,
      moneda_base: params.monedaBase,
      tasas_faltantes: [],
    };
  });

  return {
    moneda_base: params.monedaBase,
    puntos,
  };
}
