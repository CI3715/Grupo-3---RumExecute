"use client";

import React, { createContext, useContext, useState, useEffect, useCallback, useRef } from "react";
import { useAuth } from "./AuthContext";
import { useCuentas } from "../hooks/useCuentas";
import {
  MonedaItem,
  TasaCambioItem,
  ResumenPatrimonioData,
  EntradaRegistroTasa,
  EntradaCrearMoneda,
} from "../types/tasas";
import {
  obtenerFechaHoyISO,
  listarMonedas,
  obtenerMonedaBase,
  cambiarMonedaBase,
  registrarTasa,
  eliminarTasa,
  listarHistorialTasas,
  consultarPatrimonio,
  crearMonedaPropia,
} from "../services/tasasService";
import { verificarEstadoServidor } from "../services/authService";
import { sincronizarCambios } from "../services/syncService";
import {
  obtenerConfiguracionSync,
  sincronizarTodosLosDestinos,
} from "../services/respaldoService";
import {
  AvisoCrucePresupuesto,
  evaluarAvisosCrucePresupuesto,
  listarCategoriasArbol,
  obtenerMesActualISO,
} from "../services/presupuestosService";
import { EntradaMovimientoForm } from "../components/modals/ModalNuevoMovimiento";

interface AvisoGlobal {
  tipo: "exito" | "error";
  texto: string;
}

interface LibroContextValue {
  // Cuentas y movimientos (de useCuentas)
  cuentas: ReturnType<typeof useCuentas>["cuentas"];
  subtotales: ReturnType<typeof useCuentas>["subtotales"];
  saldosIniciales: ReturnType<typeof useCuentas>["saldosIniciales"];
  movimientosPorCuenta: ReturnType<typeof useCuentas>["movimientosPorCuenta"];
  categoriasGasto: ReturnType<typeof useCuentas>["categoriasGasto"];
  categoriasIngreso: ReturnType<typeof useCuentas>["categoriasIngreso"];
  errorValidacion: ReturnType<typeof useCuentas>["errorValidacion"];
  setErrorValidacion: ReturnType<typeof useCuentas>["setErrorValidacion"];
  vistaCuentas: ReturnType<typeof useCuentas>["vista"];
  setVistaCuentas: ReturnType<typeof useCuentas>["setVista"];
  cuentaActivaDetalle: ReturnType<typeof useCuentas>["cuentaActivaDetalle"];
  abrirDetalleCuenta: ReturnType<typeof useCuentas>["abrirDetalleCuenta"];
  setCuentaSeleccionadaId: ReturnType<typeof useCuentas>["setCuentaSeleccionadaId"];
  cargarCuentasTauri: ReturnType<typeof useCuentas>["cargarCuentasTauri"];
  cargarCategoriasTauri: ReturnType<typeof useCuentas>["cargarCategoriasTauri"];
  handleCrearCuenta: ReturnType<typeof useCuentas>["handleCrearCuenta"];
  handleCrearCategoria: ReturnType<typeof useCuentas>["handleCrearCategoria"];
  registrarMovimientoConSeguimiento: (m: EntradaMovimientoForm) => Promise<boolean>;
  handleCorregirMovimiento: ReturnType<typeof useCuentas>["handleCorregirMovimiento"];

  // Monedas, tasas y patrimonio
  fechaConsultaPatrimonio: string;
  setFechaConsultaPatrimonio: (f: string) => void;
  monedaBaseActual: string;
  monedasDisponibles: MonedaItem[];
  tasasHistorial: TasaCambioItem[];
  patrimonioData: ResumenPatrimonioData | null;
  filtroParHistorial: { origen?: string; destino?: string } | null;
  setFiltroParHistorial: (f: { origen?: string; destino?: string } | null) => void;
  cargarMonedasYBase: () => Promise<void>;
  cargarTasas: () => Promise<void>;
  actualizarPatrimonio: () => Promise<void>;
  handleCambiarMonedaBase: (nuevaBase: string) => Promise<void>;
  handleGuardarTasa: (entrada: EntradaRegistroTasa) => Promise<void>;
  handleEliminarTasa: (idTasa: string) => Promise<void>;
  handleCrearMoneda: (entrada: EntradaCrearMoneda) => Promise<void>;

  // Sincronización, conectividad y avisos globales
  servidorOffline: boolean;
  sincronizandoGlobal: boolean;
  avisoGlobal: AvisoGlobal | null;
  setAvisoGlobal: (a: AvisoGlobal | null) => void;
  avisosPresupuesto: AvisoCrucePresupuesto[];
  descartarAvisoPresupuesto: (idx: number) => void;
  handleSincronizacionGlobal: () => Promise<void>;
  recargarTodoLibro: () => Promise<void>;

  // Control de modales globales (Auth y Acerca De)
  modalAuth: boolean;
  modoAuth: "login" | "registro";
  abrirModalAuth: (modo: "login" | "registro") => void;
  cerrarModalAuth: () => void;
  modalAcercaDe: boolean;
  setModalAcercaDe: (abierto: boolean) => void;
}

const LibroContext = createContext<LibroContextValue | null>(null);

export function LibroProvider({ children }: { children: React.ReactNode }) {
  const { usuario, setAvisoSesion, estadoLibro, contextoLibro } = useAuth();
  const [servidorOffline, setServidorOffline] = useState(false);
  const [sincronizandoGlobal, setSincronizandoGlobal] = useState(false);

  const generacionActualRef = useRef<number | undefined>(undefined);

  generacionActualRef.current = estadoLibro === "listo" ? contextoLibro?.generacion : undefined;

  const [avisoGlobal, setAvisoGlobal] = useState<AvisoGlobal | null>(null);
  const [avisosPresupuesto, setAvisosPresupuesto] = useState<AvisoCrucePresupuesto[]>([]);

  const [modalAuth, setModalAuth] = useState(false);
  const [modoAuth, setModoAuth] = useState<"login" | "registro">("login");
  const [modalAcercaDe, setModalAcercaDe] = useState(false);

  const {
    cuentas,
    subtotales,
    saldosIniciales,
    movimientosPorCuenta,
    categoriasGasto,
    categoriasIngreso,
    errorValidacion,
    setErrorValidacion,
    vista: vistaCuentas,
    setVista: setVistaCuentas,
    cuentaActivaDetalle,
    abrirDetalleCuenta,
    setCuentaSeleccionadaId,
    cargarCuentasTauri,
    cargarCategoriasTauri,
    handleCrearCuenta,
    handleCrearCategoria,
    handleRegistrarMovimiento,
    handleCorregirMovimiento,
  } = useCuentas();

  const [fechaConsultaPatrimonio, setFechaConsultaPatrimonio] = useState<string>(obtenerFechaHoyISO());
  const [monedaBaseActual, setMonedaBaseActual] = useState<string>("USD");
  const [monedasDisponibles, setMonedasDisponibles] = useState<MonedaItem[]>([]);
  const [tasasHistorial, setTasasHistorial] = useState<TasaCambioItem[]>([]);
  const [patrimonioData, setPatrimonioData] = useState<ResumenPatrimonioData | null>(null);
  const [filtroParHistorial, setFiltroParHistorial] = useState<{ origen?: string; destino?: string } | null>(null);

  // Limpiar datos financieros cuando cambia el libro activo.
  useEffect(() => {
    setMonedaBaseActual("USD");
    setMonedasDisponibles([]);
    setTasasHistorial([]);
    setPatrimonioData(null);
    setFiltroParHistorial(null);
    setAvisosPresupuesto([]);
    setAvisoGlobal(null);
  }, [estadoLibro, contextoLibro?.generacion]);

  const cargarMonedasYBase = useCallback(async () => {
    const enTauri =
      typeof window !== "undefined" &&
      "__TAURI_INTERNALS__" in window;

    if (enTauri && (estadoLibro !== "listo" || !contextoLibro)) {
      return;
    }

    const generacionConsulta = contextoLibro?.generacion;

    try {
      const lista = await listarMonedas(generacionConsulta);
      const base = await obtenerMonedaBase(generacionConsulta);

      // Ignorar respuestas de un libro anterior.
      if (
        enTauri &&
        generacionActualRef.current !== generacionConsulta
      ) {
        return;
      }

      setMonedasDisponibles(lista);
      setMonedaBaseActual(base);
    } catch (e) {
      if (
        enTauri &&
        generacionActualRef.current !== generacionConsulta
      ) {
        return;
      }

      console.error("Error al cargar monedas:", e);
    }
  }, [estadoLibro, contextoLibro?.generacion]);

  const cargarTasas = useCallback(async () => {
    const enTauri =
      typeof window !== "undefined" &&
      "__TAURI_INTERNALS__" in window;

    if (enTauri && (estadoLibro !== "listo" || !contextoLibro)) {
      return;
    }

    const generacionConsulta = contextoLibro?.generacion;

    try {
      const lista = await listarHistorialTasas(
        undefined,
        undefined,
        generacionConsulta
      );

      // Descartar resultados de un libro anterior.
      if (
        enTauri &&
        generacionActualRef.current !== generacionConsulta
      ) {
        return;
      }

      setTasasHistorial(lista);
    } catch (e) {
      if (
        enTauri &&
        generacionActualRef.current !== generacionConsulta
      ) {
        return;
      }

      console.error("Error al cargar tasas:", e);
    }
  }, [estadoLibro, contextoLibro?.generacion]);

  const actualizarPatrimonio = useCallback(async () => {
    const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

    if (enTauri && (estadoLibro !== "listo" || !contextoLibro)) {
      return;
    }

    const generacionConsulta = contextoLibro?.generacion;

    try {
      const cuentasSimples = cuentas.map((c) => {
        const saldoIni = saldosIniciales[c.id] ?? 0;
        const movs = movimientosPorCuenta[c.id] || [];
        const totalIngresos = movs.filter((m) => m.tipo === "ingreso").reduce((s, m) => s + m.monto_num, 0);
        const totalGastos = movs.filter((m) => m.tipo === "gasto").reduce((s, m) => s + m.monto_num, 0);
        const totalAjustes = movs.filter((m) => m.tipo === "ajuste").reduce((s, m) => s + m.monto_num, 0);
        return {
          id: c.id,
          nombre: c.nombre,
          tipo: c.tipo,
          moneda: c.moneda,
          saldo: saldoIni + totalIngresos - totalGastos + totalAjustes,
        };
      });

      const res = await consultarPatrimonio(
        fechaConsultaPatrimonio,
        cuentasSimples,
        generacionConsulta
      );

      if (enTauri && generacionActualRef.current !== generacionConsulta) {
        return;
      }

      setPatrimonioData(res);
    } catch (e) {
      console.error("Error al consultar patrimonio:", e);
    }
  }, [
    cuentas,
    saldosIniciales,
    movimientosPorCuenta,
    fechaConsultaPatrimonio,
    estadoLibro,
    contextoLibro?.generacion,
  ]);

  const recargarTodoLibro = useCallback(async () => {
    await Promise.all([
      cargarCuentasTauri(),
      cargarCategoriasTauri(),
      cargarMonedasYBase(),
      cargarTasas(),
    ]);
  }, [cargarCuentasTauri, cargarCategoriasTauri, cargarMonedasYBase, cargarTasas]);

  // Cargar datos solo cuando Rust haya preparado el libro activo.
  useEffect(() => {
    if (estadoLibro !== "listo" || !contextoLibro) {
      return;
    }

    let cancelado = false;

    const iniciarLibro = async () => {
      await recargarTodoLibro();

      if (cancelado) return;

      try {
        const configuracion = await obtenerConfiguracionSync(contextoLibro.generacion);

        if (cancelado || !configuracion?.configurado) return;

        await sincronizarTodosLosDestinos(contextoLibro.generacion);

        if (!cancelado) {
          await recargarTodoLibro();
        }
      } catch (error) {
        console.error("Error en sincronización inicial:", error);
      }
    };

    void iniciarLibro();

    return () => {
      cancelado = true;
    };
  }, [recargarTodoLibro, estadoLibro, contextoLibro?.generacion]);

  // Sincronizar grupos únicamente con el libro del usuario activo.
  useEffect(() => {
    if (
      estadoLibro !== "listo" ||
      !contextoLibro ||
      !usuario ||
      servidorOffline ||
      contextoLibro.usuario_id !== usuario.id
    ) {
      return;
    }

    const generacionSync = contextoLibro.generacion;

    let cancelado = false;

    const sincronizarGrupos = async () => {
      try {
        await sincronizarCambios(generacionSync);

        // No recargar datos si cambió el usuario o el libro.
        if (cancelado) return;

        await cargarCuentasTauri();
      } catch (error) {
        if (cancelado) return;

        console.error("Error al sincronizar grupos:", error);
      }
    };

    void sincronizarGrupos();

    return () => {
      cancelado = true;
    };
  }, [
    usuario?.id,
    servidorOffline,
    estadoLibro,
    contextoLibro?.usuario_id,
    contextoLibro?.generacion,
    cargarCuentasTauri,
  ]);

  // Recalcular patrimonio cuando cambian datos base
  useEffect(() => {
    actualizarPatrimonio();
  }, [fechaConsultaPatrimonio, monedaBaseActual, cuentas, tasasHistorial, actualizarPatrimonio]);

  // Verificación de conectividad y sincronización periódica
  useEffect(() => {
    if (
      estadoLibro !== "listo" ||
      !contextoLibro ||
      (usuario && contextoLibro.usuario_id !== usuario.id)
    ) {
      return;
    }

    let cancelado = false;
    let enCurso = false;
    let ultimoActivo: boolean | null = null;

    const chequearConectividadYSincronizar = async (
      forzarSync = false
    ) => {
      if (cancelado || enCurso) return;

      enCurso = true;

      try {
        const activo = await verificarEstadoServidor();

        if (cancelado) return;

        const reconectado = ultimoActivo === false && activo;

        ultimoActivo = activo;
        setServidorOffline(!activo);

        if (activo && usuario && (reconectado || forzarSync)) {
          try {
            await sincronizarCambios(contextoLibro!.generacion);

            if (cancelado) return;

            await cargarCuentasTauri();
          } catch (err: any) {
            if (cancelado) return;

            if (err?.message?.includes("venció")) {
              setAvisoSesion("Tu sesión venció, inicia sesión de nuevo");
            } else {
              console.error("Error en sincronización periódica:", err);
            }
          }
        }
      } finally {
        enCurso = false;
      }
    };

    const intervaloPing = setInterval(
      () => void chequearConectividadYSincronizar(false),
      4000
    );

    const intervaloSync = setInterval(
      () => void chequearConectividadYSincronizar(true),
      5 * 60 * 1000
    );

    const alVolverRed = () => {
      void chequearConectividadYSincronizar(true);
    };

    window.addEventListener("online", alVolverRed);

    return () => {
      cancelado = true;

      clearInterval(intervaloPing);
      clearInterval(intervaloSync);

      window.removeEventListener("online", alVolverRed);
    };
  }, [
    usuario?.id,
    estadoLibro,
    contextoLibro?.usuario_id,
    contextoLibro?.generacion,
    cargarCuentasTauri,
    setAvisoSesion,
  ]);

  const handleSincronizacionGlobal = useCallback(async () => {
    if (
      estadoLibro !== "listo" ||
      !contextoLibro ||
      (usuario && contextoLibro.usuario_id !== usuario.id)
    ) {
      return;
    }

    const generacionOperacion = contextoLibro.generacion;

    const sigueVigente = () =>
      generacionActualRef.current === generacionOperacion;

    setSincronizandoGlobal(true);
    setAvisoGlobal(null);

    const partesResumen: string[] = [];
    const errores: string[] = [];

    try {
      try {
        const resDestinos = await sincronizarTodosLosDestinos(generacionOperacion);

        if (!sigueVigente()) return;

        if (resDestinos.destinos_exitosos > 0) {
          partesResumen.push(
            `${resDestinos.destinos_exitosos} destino(s): ${resDestinos.total_enviados} enviados, ${resDestinos.total_recibidos} recibidos`
          );
        }

        if (resDestinos.destinos_fallidos.length > 0) {
          errores.push(
            resDestinos.destinos_fallidos
              .map((f) => `${f.alias}: ${f.motivo}`)
              .join(" · ")
          );
        }
      } catch (error) {
        if (!sigueVigente()) return;
        console.error("Error al sincronizar destinos:", error);
      }

      if (!sigueVigente()) return;

      if (usuario && !servidorOffline) {
        try {
          const resGrupos = await sincronizarCambios(generacionOperacion);

          if (!sigueVigente()) return;

          const cambiosGrupos =
            resGrupos.operaciones_offline_despachadas +
            resGrupos.eventos_aplicados;

          partesResumen.push(
            cambiosGrupos > 0
              ? `Grupos: ${cambiosGrupos} actualización(es)`
              : "Grupos al día"
          );
        } catch (err: any) {
          if (!sigueVigente()) return;

          if (err?.message?.includes("venció")) {
            setAvisoSesion(
              "Tu sesión venció, inicia sesión de nuevo"
            );
          } else {
            errores.push(
              err?.message ||
                "No se pudieron sincronizar los grupos."
            );
          }
        }
      }

      if (!sigueVigente()) return;

      await recargarTodoLibro();

      if (!sigueVigente()) return;

      if (errores.length > 0 && partesResumen.length === 0) {
        setAvisoGlobal({
          tipo: "error",
          texto: errores.join(" · "),
        });
      } else if (partesResumen.length > 0) {
        setAvisoGlobal({
          tipo: "exito",
          texto: `Sincronización global completada (${partesResumen.join(" · ")}).${
            errores.length > 0
              ? ` Avisos: ${errores.join(" · ")}`
              : ""
          }`,
        });
      } else {
        setAvisoGlobal({
          tipo: "exito",
          texto:
            "Todo está al día. Configura destinos en Respaldo o inicia sesión para sincronizar grupos.",
        });
      }
    } finally {
      if (sigueVigente()) {
        setSincronizandoGlobal(false);
      }
    }
  }, [
    usuario,
    servidorOffline,
    estadoLibro,
    contextoLibro?.generacion,
    contextoLibro?.usuario_id,
    recargarTodoLibro,
    setAvisoSesion,
  ]);

  useEffect(() => {
    setSincronizandoGlobal(false);
    setAvisoGlobal(null);
  }, [estadoLibro, contextoLibro?.generacion]);

  const handleCambiarMonedaBase = async (nuevaBase: string) => {
    const generacionOperacion = estadoLibro === "listo" ? contextoLibro?.generacion : undefined;

    const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

    if (enTauri && generacionOperacion === undefined) {
      throw new Error("El libro todavía no está preparado.");
    }

    await cambiarMonedaBase(nuevaBase, generacionOperacion);

    if (enTauri && generacionActualRef.current !== generacionOperacion) {
      return;
    }

    setMonedaBaseActual(nuevaBase);
    await actualizarPatrimonio();
  };

  const handleGuardarTasa = async (entrada: EntradaRegistroTasa) => {
    const generacionOperacion = estadoLibro === "listo" ? contextoLibro?.generacion : undefined;

    const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

    if (enTauri && generacionOperacion === undefined) {
      throw new Error("El libro todavía no está preparado.");
    }

    await registrarTasa(entrada, generacionOperacion);

    if (enTauri && generacionActualRef.current !== generacionOperacion) {
      return;
    }
    await cargarTasas();
    await actualizarPatrimonio();
  };

  const handleEliminarTasa = async (idTasa: string) => {
    const generacionOperacion = estadoLibro === "listo" ? contextoLibro?.generacion : undefined;

    const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

    if (enTauri && generacionOperacion === undefined) {
      throw new Error("El libro todavía no está preparado.");
    }

    await eliminarTasa(idTasa, generacionOperacion);

    if (enTauri && generacionActualRef.current !== generacionOperacion) {
      return;
    }
    await cargarTasas();
    await actualizarPatrimonio();
  };

  const handleCrearMoneda = async (entrada: EntradaCrearMoneda) => {
    const generacionOperacion =
      estadoLibro === "listo" ? contextoLibro?.generacion : undefined;

    const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

    if (enTauri && generacionOperacion === undefined) {
      throw new Error("El libro todavía no está preparado.");
    }

    await crearMonedaPropia(entrada, generacionOperacion);

    if (enTauri && generacionActualRef.current !== generacionOperacion) {
      return;
    }

    await cargarMonedasYBase();
  };

  const registrarMovimientoConSeguimiento = async (m: EntradaMovimientoForm): Promise<boolean> => {
    const ok = await handleRegistrarMovimiento(m, (avisosTauri) => {
      setAvisosPresupuesto((prev) => [...avisosTauri, ...prev]);
    });
    if (ok && cuentaActivaDetalle) {
      abrirDetalleCuenta(cuentaActivaDetalle.id);
      const enModoTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
      if (!enModoTauri && m.tipo === "gasto") {
        const mesMov = (m.fecha || "").slice(0, 7) || obtenerMesActualISO();
        const montoNum = parseFloat(m.monto.replace(",", ".")) || 0;
        const movSimulado = {
          id: `tmp-${Date.now()}`,
          id_cuenta: m.id_cuenta,
          tipo: "gasto" as const,
          monto_num: montoNum,
          monto_formateado: m.monto,
          fecha: m.fecha,
          categoria: m.categoria_nombre || m.categoria,
          nota: m.nota,
          estado: "vigente" as const,
        };
        const movsConNuevo = {
          ...movimientosPorCuenta,
          [m.id_cuenta]: [movSimulado, ...(movimientosPorCuenta[m.id_cuenta] || [])],
        };
        listarCategoriasArbol(categoriasGasto, categoriasIngreso)
          .then((arbol) => {
            const nuevosAvisos = evaluarAvisosCrucePresupuesto({
              mes: mesMov,
              monedaBase: monedaBaseActual,
              cuentas,
              movimientosPorCuenta: movsConNuevo,
              tasas: tasasHistorial,
              arbol,
            });
            if (nuevosAvisos.length > 0) {
              setAvisosPresupuesto((prev) => [...nuevosAvisos, ...prev]);
            }
          })
          .catch(() => {});
      }
    }
    return ok;
  };

  return (
    <LibroContext.Provider
      value={{
        cuentas,
        subtotales,
        saldosIniciales,
        movimientosPorCuenta,
        categoriasGasto,
        categoriasIngreso,
        errorValidacion,
        setErrorValidacion,
        vistaCuentas,
        setVistaCuentas,
        cuentaActivaDetalle,
        abrirDetalleCuenta,
        setCuentaSeleccionadaId,
        cargarCuentasTauri,
        cargarCategoriasTauri,
        handleCrearCuenta,
        handleCrearCategoria,
        registrarMovimientoConSeguimiento,
        handleCorregirMovimiento,
        fechaConsultaPatrimonio,
        setFechaConsultaPatrimonio,
        monedaBaseActual,
        monedasDisponibles,
        tasasHistorial,
        patrimonioData,
        filtroParHistorial,
        setFiltroParHistorial,
        cargarMonedasYBase,
        cargarTasas,
        actualizarPatrimonio,
        handleCambiarMonedaBase,
        handleGuardarTasa,
        handleEliminarTasa,
        handleCrearMoneda,
        servidorOffline,
        sincronizandoGlobal,
        avisoGlobal,
        setAvisoGlobal,
        avisosPresupuesto,
        descartarAvisoPresupuesto: (idx) =>
          setAvisosPresupuesto((prev) => prev.filter((_, i) => i !== idx)),
        handleSincronizacionGlobal,
        recargarTodoLibro,
        modalAuth,
        modoAuth,
        abrirModalAuth: (modo) => {
          setModoAuth(modo);
          setModalAuth(true);
        },
        cerrarModalAuth: () => setModalAuth(false),
        modalAcercaDe,
        setModalAcercaDe,
      }}
    >
      {children}
    </LibroContext.Provider>
  );
}

export function useLibro(): LibroContextValue {
  const ctx = useContext(LibroContext);
  if (!ctx) {
    throw new Error("useLibro debe usarse dentro de un LibroProvider");
  }
  return ctx;
}
