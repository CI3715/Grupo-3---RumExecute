"use client";
import { useState, useMemo, useCallback, useEffect, useRef } from "react";
import { invoke } from "../services/tauriInvoke";
import { CuentaItem } from "../views/cuentas/ListaCuentas";
import { SubtotalMoneda } from "../views/cuentas/SubtotalesGrid";
import { EntradaCuentaForm, ErrorValidacion } from "../components/modals/ModalNuevaCuenta";
import { EntradaMovimientoForm } from "../components/modals/ModalNuevoMovimiento";
import { EntradaCorreccionForm, MovimientoItem } from "../components/modals/ModalCorregirMovimiento";
import { DetalleCuentaData } from "../views/cuentas/DetalleCuenta";
import { useAuth } from "../context/AuthContext";
import {
  AvisoCrucePresupuesto,
  AvisoPresupuestoRust,
  extraerMensajeErrorTauri,
  mapearAvisosPresupuestoTauri,
} from "../services/presupuestosService";
import {
  CATEGORIAS_GASTO,
  CATEGORIAS_INGRESO,
  formatearMonto,
  formatearMontoConSigno,
  calcularTotalesCuenta,
} from "../utils/formato";
export interface EntradaNuevaCategoriaForm {
  nombre: string;
  tipo: "gasto" | "ingreso";
}
interface CuentaRust {
  id: string;
  nombre: string;
  tipo: string;
  moneda: string;
  saldo_inicial: { cantidad: string | number; moneda: string };
}
interface ResumenCuentasRust {
  cuentas: CuentaRust[];
  subtotales_por_moneda: Array<{ cantidad: string | number; moneda: string }>;
}
const STORAGE_KEY_LIBRO_LOCAL = "cuentas_claras_libro_local_v1";
const enTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
export function useCuentas() {
  const [vista, setVista] = useState<"cuentas" | "detalle">("cuentas");
  const [cuentaSeleccionadaId, setCuentaSeleccionadaId] = useState<string | null>(null);
  const [hidratado, setHidratado] = useState(false);
  const [cuentas, setCuentas] = useState<CuentaItem[]>([]);
  const [subtotales, setSubtotales] = useState<SubtotalMoneda[]>([]);
  const [saldosIniciales, setSaldosIniciales] = useState<Record<string, number>>({});
  const [movimientosPorCuenta, setMovimientosPorCuenta] = useState<Record<string, MovimientoItem[]>>({});
  const [categoriasGasto, setCategoriasGasto] = useState<string[]>(CATEGORIAS_GASTO);
  const [categoriasIngreso, setCategoriasIngreso] = useState<string[]>(CATEGORIAS_INGRESO);
  const [errorValidacion, setErrorValidacion] = useState<ErrorValidacion | null>(null);
  const { contextoLibro, estadoLibro } = useAuth();
  const generacionLibro = estadoLibro === "listo" ? contextoLibro?.generacion : undefined;
  const generacionActualRef = useRef(generacionLibro);
  generacionActualRef.current = generacionLibro;

  useEffect(() => {
    if (!enTauri()) return;

    // Se inicia una transicióñ o se activa otro libro
    setCuentas([]);
    setSubtotales([]);
    setSaldosIniciales({});
    setMovimientosPorCuenta({});
    setCategoriasGasto(CATEGORIAS_GASTO);
    setCategoriasIngreso(CATEGORIAS_INGRESO);
    setCuentaSeleccionadaId(null);
    setVista("cuentas");
    setErrorValidacion(null);
  }, [generacionLibro]);

  // Hidratación del libro personal local del dispositivo (INV-16 / RES-02: independiente de la sesión de usuario)
  const recargarLibroLocalWeb = useCallback(() => {
    if (enTauri() || typeof window === "undefined") return;
    try {
      const guardado =
        localStorage.getItem(STORAGE_KEY_LIBRO_LOCAL) ||
        localStorage.getItem("cuentas_claras_libro_v2_sin_sesion");
      if (guardado) {
        const parsed = JSON.parse(guardado);
        setCuentas(Array.isArray(parsed.cuentas) ? parsed.cuentas : []);
        setSaldosIniciales(parsed.saldosIniciales || {});
        setMovimientosPorCuenta(parsed.movimientosPorCuenta || {});
        setCategoriasGasto(
          Array.isArray(parsed.categoriasGasto) && parsed.categoriasGasto.length > 0
            ? parsed.categoriasGasto
            : CATEGORIAS_GASTO
        );
        setCategoriasIngreso(
          Array.isArray(parsed.categoriasIngreso) && parsed.categoriasIngreso.length > 0
            ? parsed.categoriasIngreso
            : CATEGORIAS_INGRESO
        );
      }
    } catch {
      setCuentas([]);
      setSaldosIniciales({});
      setMovimientosPorCuenta({});
    } finally {
      setHidratado(true);
    }
  }, []);
  // Persistencia automática en el dispositivo y recálculo de subtotales
  useEffect(() => {
    if (enTauri() || !hidratado || typeof window === "undefined") return;
    try {
      localStorage.setItem(
        STORAGE_KEY_LIBRO_LOCAL,
        JSON.stringify({
          cuentas,
          saldosIniciales,
          movimientosPorCuenta,
          categoriasGasto,
          categoriasIngreso,
        })
      );
    } catch {
      // Ignorar errores de cuota
    }
    const monedas = Array.from(new Set(cuentas.map((c) => c.moneda)));
    const nuevosSubtotales: SubtotalMoneda[] = monedas.map((codMoneda) => {
      const cuentasMoneda = cuentas.filter((c) => c.moneda === codMoneda);
      const total = cuentasMoneda.reduce((acum, c) => {
        const saldoIni = saldosIniciales[c.id] ?? 0;
        const movs = movimientosPorCuenta[c.id] || [];
        const { saldoActual } = calcularTotalesCuenta(saldoIni, movs);
        return acum + saldoActual;
      }, 0);
      return {
        moneda: codMoneda,
        subtotal_formateado: formatearMonto(total, codMoneda),
        cantidad_cuentas: cuentasMoneda.length,
      };
    });
    setSubtotales(nuevosSubtotales);
  }, [hidratado, cuentas, saldosIniciales, movimientosPorCuenta, categoriasGasto, categoriasIngreso]);
  const cargarCuentasTauri = useCallback(async () => {
    if (!enTauri()) return;
    if (generacionLibro === undefined) return;

    const generacionConsulta = generacionLibro;

    try {
      const res = await invoke<ResumenCuentasRust>("listar_cuentas", {
        generacionLibro: generacionConsulta,
      });
      if (!res?.cuentas) return;
      const mapaSaldos: Record<string, number> = {};
      const mapaMovs: Record<string, MovimientoItem[]> = {};
      const detalles = await Promise.all(
        res.cuentas.map(async (c) => {
          try {
            const d = await invoke<any>("obtener_detalle_cuenta", {
              idCuenta: c.id,
              generacionLibro: generacionConsulta,
            });
            return { id: c.id, detalle: d };
          } catch {
            return { id: c.id, detalle: null };
          }
        })
      );
      const nuevasCuentas: CuentaItem[] = res.cuentas.map((c) => {
        const saldoIniNum = Number(c.saldo_inicial?.cantidad ?? 0);
        mapaSaldos[c.id] = saldoIniNum;
        const info = detalles.find((d) => d.id === c.id)?.detalle;
        let saldoActualNum = saldoIniNum;
        if (info?.saldo_actual) {
          saldoActualNum = Number(info.saldo_actual.cantidad ?? saldoIniNum);
        }
        if (info && Array.isArray(info.movimientos)) {
          const idsCorregidos = new Set<string>();
          for (const m of info.movimientos) {
            const tipoNorm = (typeof m.tipo === "string" ? m.tipo : m.tipo?.tipo || "gasto").toLowerCase();
            if (tipoNorm === "ajuste" && m.id_movimiento_referenciado) {
              idsCorregidos.add(String(m.id_movimiento_referenciado));
            }
          }

          const movs: MovimientoItem[] = info.movimientos.map((m: any) => {
            const montoNum = Number(m.monto?.cantidad ?? m.monto ?? 0);
            const tipoNorm = (typeof m.tipo === "string" ? m.tipo : m.tipo?.tipo || "gasto").toLowerCase();
            const esGastoGrupo = Boolean(m.es_gasto_grupo);
            const catTexto = esGastoGrupo
              ? "Gasto de grupo"
              : typeof m.categoria === "object" && m.categoria !== null
              ? (m.categoria.nombre || m.categoria.id || "Varios")
              : (typeof m.categoria === "string" && m.categoria ? m.categoria : "Varios");
            const estadoMov =
              tipoNorm === "ajuste"
                ? "ajuste"
                : idsCorregidos.has(String(m.id))
                ? "corregido"
                : "vigente";
            return {
              id: m.id,
              id_cuenta: m.id_cuenta || c.id,
              tipo: tipoNorm as "gasto" | "ingreso" | "ajuste",
              monto_num: montoNum,
              monto_formateado: formatearMontoConSigno(montoNum, c.moneda, tipoNorm),
              fecha: (m.fecha || new Date().toISOString()).split("T")[0],
              categoria: catTexto,
              nota: m.descripcion || m.nota || "",
              estado: estadoMov as "vigente" | "corregido" | "ajuste",
              id_movimiento_referenciado: m.id_movimiento_referenciado,
              es_gasto_grupo: esGastoGrupo,
            };
          });
          mapaMovs[c.id] = movs;
        }
        return {
          id: c.id,
          nombre: c.nombre,
          tipo: c.tipo,
          moneda: c.moneda,
          saldo_formateado: formatearMonto(saldoActualNum, c.moneda),
        };
      });
      const monedas = Array.from(new Set(nuevasCuentas.map((c) => c.moneda)));
      const nuevosSubtotales: SubtotalMoneda[] = monedas.map((codMoneda) => {
        const cuentasMoneda = nuevasCuentas.filter((c) => c.moneda === codMoneda);
        const total = cuentasMoneda.reduce((acum, c) => {
          const saldo = detalles.find((d) => d.id === c.id)?.detalle?.saldo_actual?.cantidad;
          return acum + Number(saldo ?? mapaSaldos[c.id] ?? 0);
        }, 0);
        return {
          moneda: codMoneda,
          subtotal_formateado: formatearMonto(total, codMoneda),
          cantidad_cuentas: cuentasMoneda.length,
        };
      });

      if (generacionActualRef.current !== generacionConsulta) {
        return;
      }

      setSaldosIniciales(mapaSaldos);
      setMovimientosPorCuenta(mapaMovs);
      setCuentas(nuevasCuentas);
      setSubtotales(nuevosSubtotales);
    } catch (e) {
      console.error("Error al cargar cuentas de Tauri:", e);
    }
  }, [generacionLibro]);

  useEffect(() => {
    recargarLibroLocalWeb();
    if (typeof window === "undefined") return;
    const onLibroActualizado = () => {
      if (enTauri()) {
        cargarCuentasTauri();
      } else {
        recargarLibroLocalWeb();
      }
    };
    window.addEventListener("cuentas-claras:libro-actualizado", onLibroActualizado);
    return () => window.removeEventListener("cuentas-claras:libro-actualizado", onLibroActualizado);
  }, [recargarLibroLocalWeb, cargarCuentasTauri]);

  const cargarCategoriasTauri = useCallback(async () => {
    if (!enTauri()) return;
    if (generacionLibro === undefined) return;

    const generacionConsulta = generacionLibro;

    try {
      const res = await invoke<any>("listar_categorias", {
        generacionLibro,
      });

      if (generacionActualRef.current !== generacionConsulta) {
        return;
      }

      if (res) {
        if (Array.isArray(res)) {
          const gastos = res
            .filter((c: any) => c.tipo?.toLowerCase?.() === "gasto" || c.tipo === "gasto")
            .map((c: any) => (typeof c === "string" ? c : c.nombre));
          const ingresos = res
            .filter((c: any) => c.tipo?.toLowerCase?.() === "ingreso" || c.tipo === "ingreso")
            .map((c: any) => (typeof c === "string" ? c : c.nombre));
          if (gastos.length > 0) setCategoriasGasto(gastos);
          if (ingresos.length > 0) setCategoriasIngreso(ingresos);
        } else if (typeof res === "object") {
          if (Array.isArray(res.gastos) && res.gastos.length > 0) {
            setCategoriasGasto(res.gastos.map((c: any) => (typeof c === "string" ? c : c.nombre)));
          }
          if (Array.isArray(res.ingresos) && res.ingresos.length > 0) {
            setCategoriasIngreso(res.ingresos.map((c: any) => (typeof c === "string" ? c : c.nombre)));
          }
        }
      }
    } catch (e) {
      console.error("Error al cargar categorías de Tauri:", e);
    }
  }, [generacionLibro]);
  const handleCrearCuenta = async (entrada: EntradaCuentaForm): Promise<boolean> => {
    setErrorValidacion(null);
    if (enTauri()) {
      if (generacionLibro === undefined) {
        setErrorValidacion({
          campo: "general",
          mensaje: "El libro todavía no está preparado.",
        });
        return false;
      }

      const generacionOperacion = generacionLibro;

      try {
        await invoke("crear_cuenta", {
          entrada,
          generacionLibro: generacionOperacion,
        });

        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        await cargarCuentasTauri();
        return true;
      } catch (err: any) {
        setErrorValidacion({
          campo: err?.campo || "general",
          mensaje: err?.mensaje || (typeof err === "string" ? err : "Error al registrar la cuenta"),
        });
        return false;
      }
    }
    if (!entrada.nombre.trim()) {
      setErrorValidacion({ campo: "nombre", mensaje: "El nombre de la cuenta no puede estar vacío." });
      return false;
    }
    if (cuentas.some((c) => c.nombre.trim().toLowerCase() === entrada.nombre.trim().toLowerCase())) {
      setErrorValidacion({
        campo: "nombre",
        mensaje: `Ya existe una cuenta con el nombre '${entrada.nombre}'. Elige un nombre distinto.`,
      });
      return false;
    }
    const nuevaId = `cta-${Date.now()}`;
    const saldoNum = parseFloat(entrada.saldo_inicial.replace(",", "."));
    const nuevaCuenta: CuentaItem = {
      id: nuevaId,
      nombre: entrada.nombre,
      tipo: entrada.tipo,
      moneda: entrada.moneda,
      saldo_formateado: formatearMonto(saldoNum, entrada.moneda),
    };
    setSaldosIniciales((prev) => ({ ...prev, [nuevaId]: saldoNum }));
    setCuentas((prev) => [...prev, nuevaCuenta]);
    return true;
  };
  const handleCrearCategoria = async (entrada: EntradaNuevaCategoriaForm): Promise<boolean> => {
    setErrorValidacion(null);
    const nombreLimpio = entrada.nombre.trim();
    if (!nombreLimpio) {
      const err = { campo: "categoria", mensaje: "El nombre de la categoría no puede estar vacío." };
      setErrorValidacion(err);
      throw err;
    }
    if (enTauri()) {
      if (generacionLibro === undefined) {
        const errorObj = {
          campo: "categoria",
          mensaje: "El libro todavía no está preparado.",
        };
        setErrorValidacion(errorObj);
        throw errorObj;
      }
    
      const generacionOperacion = generacionLibro;
    
      try {
        await invoke("crear_categoria", {
          entrada: {
            nombre: nombreLimpio,
            tipo: entrada.tipo,
          },
          generacionLibro: generacionOperacion,
        });
      
        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }
      
        await cargarCategoriasTauri();
      
        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }
      
        if (entrada.tipo === "gasto") {
          setCategoriasGasto((prev) =>
            prev.includes(nombreLimpio) ? prev : [...prev, nombreLimpio]
          );
        } else {
          setCategoriasIngreso((prev) =>
            prev.includes(nombreLimpio) ? prev : [...prev, nombreLimpio]
          );
        }
      
        return true;
      } catch (err: any) {
        // No mostrar errores procedentes de una sesión anterior.
        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }
      
        const errorObj = {
          campo: err?.campo || "categoria",
          mensaje:
            err?.mensaje ||
            (typeof err === "string" ? err : "Error al crear la categoría"),
        };
      
        setErrorValidacion(errorObj);
        throw errorObj;
      }
    }
    if (entrada.tipo === "gasto") {
      setCategoriasGasto((prev) => [...prev, nombreLimpio]);
    } else {
      setCategoriasIngreso((prev) => [...prev, nombreLimpio]);
    }
    return true;
  };
  const handleRegistrarMovimiento = async (
    entrada: EntradaMovimientoForm,
    onAvisosPresupuesto?: (avisos: AvisoCrucePresupuesto[]) => void
  ): Promise<boolean> => {
    setErrorValidacion(null);
    const hoy = new Date().toISOString().split("T")[0];
    const fechaMovimiento = entrada.fecha?.trim() || hoy;
    if (fechaMovimiento > hoy) {
      const errorObj = {
        campo: "fecha",
        mensaje: `No se permiten movimientos con fechas futuras (${fechaMovimiento} es posterior a la fecha actual ${hoy}).`,
      };
      setErrorValidacion(errorObj);
      throw errorObj;
    }
    if (entrada.esNuevaCategoria) {
      try {
        await handleCrearCategoria({
          nombre: entrada.categoria.trim(),
          tipo: entrada.tipo,
        });
      } catch (errCat: any) {
        const msg = (errCat?.mensaje || (typeof errCat === "string" ? errCat : "")).toLowerCase();
        if (!msg.includes("ya existe")) throw errCat;
      }
    }
    if (enTauri()) {
      if (generacionLibro === undefined) {
        const errorObj = {
          campo: "general",
          mensaje: "El libro todavía no está preparado.",
        };
        setErrorValidacion(errorObj);
        throw errorObj;
      }

      const generacionOperacion = generacionLibro;

      try {
        const payloadRust = {
          id_cuenta: entrada.id_cuenta,
          tipo: entrada.tipo,
          monto: entrada.monto,
          categoria: entrada.categoria,
          fecha: fechaMovimiento,
          descripcion: entrada.nota?.trim() || "Sin descripción",
        };
        const resultado = await invoke<{
          movimiento: unknown;
          avisos_presupuesto?: AvisoPresupuestoRust[];
        }>("registrar_movimiento_con_avisos", {
          entrada: payloadRust,
          generacionLibro: generacionOperacion,
        });

        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        const avisosMapeados = mapearAvisosPresupuestoTauri(resultado?.avisos_presupuesto);
        if (avisosMapeados.length > 0 && onAvisosPresupuesto) {
          onAvisosPresupuesto(avisosMapeados);
        }
        await cargarCuentasTauri();

        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        return true;
      } catch (err: any) {
        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        const errorObj = {
          campo: err?.Validacion?.campo || err?.campo || "monto",
          mensaje: extraerMensajeErrorTauri(err) || "Error al registrar el movimiento",
        };
        setErrorValidacion(errorObj);
        throw errorObj;
      }
    }
    const cuenta = cuentas.find((c) => c.id === entrada.id_cuenta);
    if (!cuenta) return false;
    const montoNum = parseFloat(entrada.monto.replace(",", "."));
    const nuevoMov: MovimientoItem = {
      id: `mov-${Date.now()}`,
      id_cuenta: entrada.id_cuenta,
      tipo: entrada.tipo,
      monto_num: montoNum,
      monto_formateado: formatearMontoConSigno(montoNum, cuenta.moneda, entrada.tipo),
      fecha: fechaMovimiento,
      categoria: entrada.categoria_nombre || entrada.categoria,
      nota: entrada.nota?.trim() || "Sin descripción",
      estado: "vigente",
    };
    setMovimientosPorCuenta((prev) => ({
      ...prev,
      [entrada.id_cuenta]: [nuevoMov, ...(prev[entrada.id_cuenta] || [])],
    }));
    return true;
  };
  const handleCorregirMovimiento = async (entrada: EntradaCorreccionForm): Promise<boolean> => {
    setErrorValidacion(null);
    if (enTauri()) {
      if (generacionLibro === undefined) {
        const errorObj = {
          campo: "general",
          mensaje: "El libro todavía no está preparado.",
        };

        setErrorValidacion(errorObj);
        throw errorObj;
      }

      const generacionOperacion = generacionLibro;

      try {
        const hoy = new Date().toISOString().split("T")[0];
        await invoke("corregir_movimiento", {
          entrada: {
            id_movimiento_original: entrada.id_movimiento_original,
            nuevo_monto: entrada.monto_correcto.trim().replace(",", "."),
            fecha: hoy,
            descripcion: entrada.motivo?.trim() || "Corrección de monto",
          },
          generacionLibro: generacionOperacion,
        });

        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        await cargarCuentasTauri();

        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        return true;
      } catch (err: any) {
        if (generacionActualRef.current !== generacionOperacion) {
          return false;
        }

        const errorObj = {
          campo: err?.campo || "monto_correcto",
          mensaje: err?.mensaje || (typeof err === "string" ? err : "Error al corregir el movimiento"),
        };
        setErrorValidacion(errorObj);
        throw errorObj;
      }
    }
    const cuenta = cuentas.find((c) => c.id === cuentaSeleccionadaId);
    if (!cuenta) return false;
    const montoNuevoNum = parseFloat(entrada.monto_correcto.replace(",", "."));
    const movsActuales = movimientosPorCuenta[cuenta.id] || [];
    const movOriginal = movsActuales.find((m) => m.id === entrada.id_movimiento_original);
    if (!movOriginal) return false;
    if (movOriginal.es_gasto_grupo) {
      const errorObj = {
        campo: "id_movimiento_original",
        mensaje: "Los gastos originados en grupos compartidos no pueden ser corregidos ni editados desde el libro personal.",
      };
      setErrorValidacion(errorObj);
      throw errorObj;
    }
    const delta = movOriginal.tipo === "gasto" ? movOriginal.monto_num - montoNuevoNum : montoNuevoNum - movOriginal.monto_num;
    const movCorregido: MovimientoItem = { ...movOriginal, estado: "corregido" };
    const movAjuste: MovimientoItem = {
      id: `adj-${Date.now()}`,
      id_cuenta: cuenta.id,
      tipo: "ajuste",
      monto_num: Math.abs(delta),
      monto_formateado: formatearMontoConSigno(Math.abs(delta), cuenta.moneda, "ajuste"),
      fecha: new Date().toISOString().split("T")[0],
      categoria: "Ajuste por corrección",
      nota: entrada.motivo?.trim() || `Corrección del movimiento #${movOriginal.id}`,
      estado: "ajuste",
      id_movimiento_referenciado: movOriginal.id,
    };
    setMovimientosPorCuenta((prev) => ({
      ...prev,
      [cuenta.id]: [movAjuste, ...prev[cuenta.id].map((m) => (m.id === movOriginal.id ? movCorregido : m))],
    }));
    return true;
  };
  const abrirDetalleCuenta = (id: string) => {
    setCuentaSeleccionadaId(id);
    setVista("detalle");
  };
  const cuentaActivaDetalle = useMemo<DetalleCuentaData | null>(() => {
    if (!cuentaSeleccionadaId) return null;
    const cuenta = cuentas.find((c) => c.id === cuentaSeleccionadaId);
    if (!cuenta) return null;
    const saldoIni = saldosIniciales[cuenta.id] ?? 0;
    const movsBrutos = movimientosPorCuenta[cuenta.id] || [];
    const movs: MovimientoItem[] = movsBrutos.map((m: any) => {
      const esGastoGrupo = Boolean(m.es_gasto_grupo);
      const catTexto = esGastoGrupo
        ? "Gasto de grupo"
        : typeof m.categoria === "object" && m.categoria !== null
        ? (m.categoria.nombre || m.categoria.id || "Varios")
        : (typeof m.categoria === "string" && m.categoria ? m.categoria : "Varios");
      const tipoNorm = (typeof m.tipo === "string" ? m.tipo : m.tipo?.tipo || "gasto").toLowerCase();
      const montoNum = Number(m.monto_num ?? m.monto?.cantidad ?? m.monto ?? 0);
      return {
        ...m,
        id: String(m.id || ""),
        id_cuenta: String(m.id_cuenta || cuenta.id),
        tipo: tipoNorm as "gasto" | "ingreso" | "ajuste",
        monto_num: montoNum,
        monto_formateado: m.monto_formateado || formatearMontoConSigno(montoNum, cuenta.moneda, tipoNorm),
        fecha: String(m.fecha || new Date().toISOString()).split("T")[0],
        categoria: String(catTexto),
        nota: String(m.nota || m.descripcion || ""),
        estado: (tipoNorm === "ajuste" ? "ajuste" : m.estado || "vigente") as "vigente" | "corregido" | "ajuste",
        id_movimiento_referenciado: m.id_movimiento_referenciado ? String(m.id_movimiento_referenciado) : undefined,
        es_gasto_grupo: esGastoGrupo,
      };
    });
    const { totalIngresos, totalGastos, totalAjustes, saldoActual } = calcularTotalesCuenta(saldoIni, movs);
    const movsOrdenados = movs
      .map((mov, idx) => ({ mov, idx }))
      .sort((a, b) => {
        const cmpFecha = String(b.mov.fecha || "").localeCompare(String(a.mov.fecha || ""));
        if (cmpFecha !== 0) return cmpFecha;
        return b.idx - a.idx;
      })
      .map((item) => item.mov);
    return {
      id: cuenta.id,
      nombre: String(cuenta.nombre),
      tipo: String(cuenta.tipo),
      moneda: String(cuenta.moneda),
      saldo_inicial_num: saldoIni,
      saldo_actual_num: saldoActual,
      total_ingresos_num: totalIngresos,
      total_gastos_num: totalGastos,
      total_ajustes_num: totalAjustes,
      movimientos: movsOrdenados,
    };
  }, [cuentaSeleccionadaId, cuentas, saldosIniciales, movimientosPorCuenta]);
  const cuentasMostradas = useMemo<CuentaItem[]>(() => {
    if (enTauri()) return cuentas;
    return cuentas.map((c) => {
      const saldoIni = saldosIniciales[c.id] ?? 0;
      const movs = movimientosPorCuenta[c.id] || [];
      const { saldoActual } = calcularTotalesCuenta(saldoIni, movs);
      return {
        ...c,
        saldo_formateado: formatearMonto(saldoActual, c.moneda),
      };
    });
  }, [cuentas, saldosIniciales, movimientosPorCuenta]);
  return {
    cuentas: cuentasMostradas,
    subtotales,
    saldosIniciales,
    movimientosPorCuenta,
    categoriasGasto,
    categoriasIngreso,
    errorValidacion,
    setErrorValidacion,
    vista,
    setVista,
    cuentaSeleccionadaId,
    setCuentaSeleccionadaId,
    abrirDetalleCuenta,
    cuentaActivaDetalle,
    cargarCuentasTauri,
    cargarCategoriasTauri,
    handleCrearCuenta,
    handleCrearCategoria,
    handleRegistrarMovimiento,
    handleCorregirMovimiento,
  };
}
