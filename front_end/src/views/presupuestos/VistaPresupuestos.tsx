"use client";

import React, { useState, useEffect, useCallback, useMemo } from "react";
import { CuentaItem } from "../cuentas/ListaCuentas";
import { MovimientoItem } from "../../components/modals/ModalCorregirMovimiento";
import { TasaCambioItem } from "../../types/tasas";
import { formatearMonto, normalizarMontoInput } from "../../utils/formato";
import { GraficaBarrasHorizontales } from "../../components/charts";
import {
  CategoriaNodo,
  TipoCategoriaArbol,
  archivarCategoria,
  calcularAvancesPresupuestosMes,
  consultarInformeGastoPorCategoria,
  crearCategoriaOSubcategoria,
  definirPresupuestoMensual,
  eliminarCategoria,
  formatearRutaCategoria,
  listarCategoriasArbol,
  obtenerMesActualISO,
  obtenerRangoMesActualISO,
  quitarPresupuestoMensual,
  renombrarCategoria,
  AvancePresupuestoItem,
  consultarAvancesPresupuestosTauri,
  FilaInformeCategoria,
  consultarInformeGastoTauri,
  extraerMensajeErrorTauri,
} from "../../services/presupuestosService";

interface VistaPresupuestosProps {
  monedaBase: string;
  cuentas: CuentaItem[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
  categoriasGasto: string[];
  categoriasIngreso: string[];
  onCategoriasActualizadas?: () => Promise<void> | void;
}

const cardStyle: React.CSSProperties = {
  backgroundColor: "var(--surface-card)",
  border: "1px solid var(--border-subtle)",
  borderRadius: "14px",
  padding: "20px 24px",
};

const rowStyle: React.CSSProperties = {
  display: "flex",
  justifyContent: "space-between",
  alignItems: "center",
  padding: "10px 14px",
  borderRadius: "10px",
  border: "1px solid var(--border-subtle)",
  gap: "10px",
  flexWrap: "wrap",
};

export default function VistaPresupuestos({
  monedaBase,
  cuentas,
  movimientosPorCuenta,
  tasas,
  categoriasGasto,
  categoriasIngreso,
  onCategoriasActualizadas,
}: VistaPresupuestosProps) {
  const [subTab, setSubTab] = useState<"presupuestos" | "informe" | "categorias">("presupuestos");
  const [arbol, setArbol] = useState<CategoriaNodo[]>([]);
  const [aviso, setAviso] = useState<{ tipo: "exito" | "error"; texto: string; ofrecerArchivarId?: string } | null>(null);

  // Estado Presupuestos
  const [mesSeleccionado, setMesSeleccionado] = useState<string>(obtenerMesActualISO());
  const [mostrarFormPresupuesto, setMostrarFormPresupuesto] = useState(false);
  const [catPresupuestoId, setCatPresupuestoId] = useState("");
  const [limiteStr, setLimiteStr] = useState("");
  const [umbralStr, setUmbralStr] = useState("80");
  const [confirmandoPresupuesto, setConfirmandoPresupuesto] = useState(false);
  const [presupuestoPorQuitar, setPresupuestoPorQuitar] = useState<{ id: string; ruta: string } | null>(null);
  const [versionPresupuestos, setVersionPresupuestos] = useState(0);
  const [avancesTauri, setAvancesTauri] = useState<AvancePresupuestoItem[]>([]);
  const [cargandoAvances, setCargandoAvances] = useState(false);
  const [errorAvances, setErrorAvances] = useState<string | null>(null);

  const esTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  // Estado Informe de Gasto por Categoría
  const rangoInicial = useMemo(() => obtenerRangoMesActualISO(), []);
  const [fechaDesde, setFechaDesde] = useState(rangoInicial.desde);
  const [fechaHasta, setFechaHasta] = useState(rangoInicial.hasta);
  const [cuentaFiltroId, setCuentaFiltroId] = useState("");
  const [informeTauri, setInformeTauri] = useState<{
    filas: FilaInformeCategoria[];
    total: number | null;
  }>({ filas: [], total: 0 });

  const [cargandoInforme, setCargandoInforme] = useState(false);
  const [errorInforme, setErrorInforme] = useState<string | null>(null);
  const [categoriaGraficaId, setCategoriaGraficaId] = useState<string | null>(null);

  // Estado Gestión de Categorías
  const [tipoGestion, setTipoGestion] = useState<TipoCategoriaArbol>("gasto");
  const [nuevoNombreCat, setNuevoNombreCat] = useState("");
  const [padreSeleccionadoId, setPadreSeleccionadoId] = useState<string>("");
  const [renombrandoId, setRenombrandoId] = useState<string | null>(null);
  const [renombrandoTexto, setRenombrandoTexto] = useState("");
  const [catPorArchivar, setCatPorArchivar] = useState<CategoriaNodo | null>(null);
  const [catPorEliminar, setCatPorEliminar] = useState<CategoriaNodo | null>(null);
  const [mostrarArchivadas, setMostrarArchivadas] = useState(false);

  const cargarArbol = useCallback(async () => {
    const lista = await listarCategoriasArbol(categoriasGasto, categoriasIngreso);
    setArbol(lista);
  }, [categoriasGasto, categoriasIngreso]);

  useEffect(() => {
    cargarArbol();
  }, [cargarArbol]);

  const todosMovimientos = useMemo(
    () => Object.values(movimientosPorCuenta).flat(),
    [movimientosPorCuenta]
  );

  const categoriasGastoActivas = useMemo(
    () => arbol.filter((c) => c.tipo === "gasto" && !c.archivada),
    [arbol]
  );

  const avancesLocales = useMemo(() => {
    void versionPresupuestos;
  
    return calcularAvancesPresupuestosMes({
      mes: mesSeleccionado,
      monedaBase,
      cuentas,
      movimientosPorCuenta,
      tasas,
      arbol,
    });
  }, [
    mesSeleccionado,
    monedaBase,
    cuentas,
    movimientosPorCuenta,
    tasas,
    arbol,
    versionPresupuestos,
  ]);
  
  useEffect(() => {
    if (!esTauri) return;
  
    let cancelado = false;
  
    setCargandoAvances(true);
    setErrorAvances(null);
    setAvancesTauri([]);
  
    consultarAvancesPresupuestosTauri(mesSeleccionado, arbol)
      .then((resultado) => {
        if (!cancelado) {
          setAvancesTauri(resultado);
        }
      })
      .catch((error) => {
        if (!cancelado) {
          setErrorAvances(extraerMensajeErrorTauri(error));
        }
      })
      .finally(() => {
        if (!cancelado) {
          setCargandoAvances(false);
        }
      });
    
    return () => {
      cancelado = true;
    };
  }, [
    esTauri,
    mesSeleccionado,
    monedaBase,
    arbol,
    versionPresupuestos,
    movimientosPorCuenta,
    tasas,
  ]);
  
  const avances = esTauri ? avancesTauri : avancesLocales;

  const informeLocalFilas = useMemo(() => {
    void versionPresupuestos;

    return consultarInformeGastoPorCategoria({
      fechaDesde,
      fechaHasta,
      idCuentaFiltro: cuentaFiltroId || undefined,
      monedaBase,
      cuentas,
      movimientosPorCuenta,
      tasas,
      arbol,
    });
  }, [
    fechaDesde,
    fechaHasta,
    cuentaFiltroId,
    monedaBase,
    cuentas,
    movimientosPorCuenta,
    tasas,
    arbol,
    versionPresupuestos,
  ]);

  const totalInformeLocal = useMemo(() => {
    if (informeLocalFilas.some((f) => f.total === null)) {
      return null;
    }

    return informeLocalFilas.reduce(
      (acc, f) => acc + (f.total || 0),
      0
    );
  }, [informeLocalFilas]);

  useEffect(() => {
    if (!esTauri || subTab !== "informe") return;

    let cancelado = false;

    if (!fechaDesde || !fechaHasta) {
      setCargandoInforme(false);
      setErrorInforme("Debes seleccionar una fecha inicial y una fecha final.");
      return;
    }

    if (fechaDesde > fechaHasta) {
      setCargandoInforme(false);
      setErrorInforme("La fecha inicial no puede ser posterior a la fecha final.");
      return;
    }

    setCargandoInforme(true);
    setErrorInforme(null);

    consultarInformeGastoTauri({
      fechaDesde,
      fechaHasta,
      idCuentaFiltro: cuentaFiltroId || undefined,
    })
      .then((resultado) => {
        if (!cancelado) setInformeTauri(resultado);
      })
      .catch((error) => {
        if (!cancelado) {
          setErrorInforme(extraerMensajeErrorTauri(error));
        }
      })
      .finally(() => {
        if (!cancelado) setCargandoInforme(false);
      });

    return () => {
      cancelado = true;
    };
  }, [
    esTauri,
    subTab,
    fechaDesde,
    fechaHasta,
    cuentaFiltroId,
    monedaBase,
    versionPresupuestos,
    movimientosPorCuenta,
    tasas,
  ]);

  const informeFilas = esTauri
    ? informeTauri.filas
    : informeLocalFilas;

  const totalInforme = esTauri
    ? informeTauri.total
    : totalInformeLocal;

  const handleGuardarPresupuesto = async (e: React.FormEvent) => {
    e.preventDefault();
    setAviso(null);
    const montoNum = parseFloat(limiteStr.replace(",", "."));
    const umbralNum = parseInt(umbralStr, 10);

    if (!catPresupuestoId) {
      setAviso({ tipo: "error", texto: "Selecciona una categoría o subcategoría de gasto." });
      return;
    }
    if (isNaN(montoNum) || montoNum <= 0) {
      setAviso({ tipo: "error", texto: "El límite mensual debe ser mayor a cero." });
      return;
    }
    if (isNaN(umbralNum) || umbralNum < 1 || umbralNum > 99) {
      setAviso({ tipo: "error", texto: "El umbral de aviso debe estar entre 1% y 99%." });
      return;
    }

    if (!confirmandoPresupuesto) {
      setConfirmandoPresupuesto(true);
      return;
    }

    try {
      await definirPresupuestoMensual({
        id_categoria: catPresupuestoId,
        monto_limite: montoNum,
        moneda_base: monedaBase,
        umbral_porcentaje: umbralNum,
        mes_inicio: mesSeleccionado,
      });
      setVersionPresupuestos((v) => v + 1);
      setMostrarFormPresupuesto(false);
      setConfirmandoPresupuesto(false);
      setLimiteStr("");
      setUmbralStr("80");
      setCatPresupuestoId("");
      setAviso({ tipo: "exito", texto: "Límite de presupuesto guardado correctamente." });
    } catch (err: any) {
      setConfirmandoPresupuesto(false);
      setAviso({ tipo: "error", texto: err?.message || "No se pudo guardar el presupuesto." });
    }
  };

  const handleCrearCategoria = async (e: React.FormEvent) => {
    e.preventDefault();
    setAviso(null);
    try {
      await crearCategoriaOSubcategoria({
        nombre: nuevoNombreCat,
        tipo: tipoGestion,
        id_padre: padreSeleccionadoId || null,
      });
      setNuevoNombreCat("");
      setPadreSeleccionadoId("");
      await cargarArbol();
      await onCategoriasActualizadas?.();
      setAviso({
        tipo: "exito",
        texto: padreSeleccionadoId ? "Subcategoría creada." : "Categoría creada.",
      });
    } catch (err: any) {
      setAviso({ tipo: "error", texto: err?.message || "No se pudo crear la categoría." });
    }
  };

  const handleRenombrar = async (idCat: string) => {
    setAviso(null);
    try {
      await renombrarCategoria(idCat, renombrandoTexto);
      setRenombrandoId(null);
      setRenombrandoTexto("");
      await cargarArbol();
      await onCategoriasActualizadas?.();
      setAviso({ tipo: "exito", texto: "Categoría renombrada." });
    } catch (err: any) {
      setAviso({ tipo: "error", texto: err?.message || "No se pudo renombrar." });
    }
  };

  const handleIntentarEliminar = async (cat: CategoriaNodo) => {
    setAviso(null);
    try {
      await eliminarCategoria(cat.id, todosMovimientos);
      await cargarArbol();
      await onCategoriasActualizadas?.();
      setAviso({ tipo: "exito", texto: `Categoría '${cat.nombre}' eliminada.` });
    } catch (err: any) {
      setAviso({
        tipo: "error",
        texto: err?.message || "No se puede eliminar esta categoría.",
        ofrecerArchivarId: cat.id,
      });
    }
  };

  const raicesTipoActual = useMemo(
    () => arbol.filter((c) => c.tipo === tipoGestion && c.id_padre === null && (mostrarArchivadas || !c.archivada)),
    [arbol, tipoGestion, mostrarArchivadas]
  );

  const hayDuplicadas = useMemo(() => arbol.some((c) => c.hermana_duplicada), [arbol]);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "20px" }}>
      <div className="hero-section">
        <div>
          <h1 className="hero-title">Presupuestos y Categorías</h1>
          <p className="hero-subtitle">
            Organiza tus gastos por categorías y subcategorías, define límites mensuales y consulta tu avance en {monedaBase}.
          </p>
        </div>
        <div style={{ display: "flex", gap: "8px", flexWrap: "wrap" }}>
          <button
            type="button"
            onClick={() => { setSubTab("presupuestos"); setAviso(null); }}
            className={subTab === "presupuestos" ? "btn btn-primary" : "btn btn-secondary"}
          >
            Presupuestos ({avances.length})
          </button>
          <button
            type="button"
            onClick={() => { setSubTab("informe"); setAviso(null); }}
            className={subTab === "informe" ? "btn btn-primary" : "btn btn-secondary"}
          >
            Gasto por Categoría
          </button>
          <button
            type="button"
            onClick={() => { setSubTab("categorias"); setAviso(null); }}
            className={subTab === "categorias" ? "btn btn-primary" : "btn btn-secondary"}
          >
            Categorías
          </button>
        </div>
      </div>

      {aviso && (
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            gap: "12px",
            flexWrap: "wrap",
            padding: "12px 16px",
            borderRadius: "10px",
            fontSize: "13px",
            fontWeight: 600,
            backgroundColor: aviso.tipo === "exito" ? "#ECFDF5" : "#FEF2F2",
            color: aviso.tipo === "exito" ? "#065F46" : "#991B1B",
            border: `1px solid ${aviso.tipo === "exito" ? "#A7F3D0" : "#FCA5A5"}`,
          }}
        >
          <span>{aviso.texto}</span>
          <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
            {aviso.ofrecerArchivarId && (
              <button
                type="button"
                className="btn btn-secondary"
                style={{ fontSize: "12px", padding: "4px 10px" }}
                onClick={async () => {
                  await archivarCategoria(aviso.ofrecerArchivarId!);
                  await cargarArbol();
                  await onCategoriasActualizadas?.();
                  setAviso({ tipo: "exito", texto: "Categoría archivada. Se conservará en tus informes anteriores." });
                }}
              >
                Archivar en su lugar
              </button>
            )}
            <button
              type="button"
              onClick={() => setAviso(null)}
              style={{ background: "none", border: "none", fontWeight: 700, cursor: "pointer", color: "inherit" }}
            >
              ✕
            </button>
          </div>
        </div>
      )}

      {/* SUBTAB 1: PRESUPUESTOS MENSUALES */}
      {subTab === "presupuestos" && (
        <div style={{ display: "flex", flexDirection: "column", gap: "18px" }}>
          <div style={{ ...cardStyle, display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: "12px" }}>
            <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
              <label style={{ fontSize: "13px", fontWeight: 700, color: "var(--text-secondary)" }}>Mes:</label>
              <div style={{ display: "flex", gap: "6px" }}>
                <select
                  className="form-select"
                  style={{ width: "145px", minWidth: "145px" }}
                  value={mesSeleccionado.slice(5, 7)}
                  onChange={(e) =>
                    setMesSeleccionado(
                      `${mesSeleccionado.slice(0, 4)}-${e.target.value}`
                    )
                  }
                >
                  {[
                    "Enero", "Febrero", "Marzo", "Abril",
                    "Mayo", "Junio", "Julio", "Agosto",
                    "Septiembre", "Octubre", "Noviembre", "Diciembre",
                  ].map((nombre, i) => (
                    <option key={i} value={String(i + 1).padStart(2, "0")}>
                      {nombre}
                    </option>
                  ))}
                </select>
                <select
                  className="form-select"
                  value={mesSeleccionado.slice(0, 4)}
                  onChange={(e) =>
                    setMesSeleccionado(
                      `${e.target.value}-${mesSeleccionado.slice(5, 7)}`
                    )
                  }
                >
                  {Array.from(
                    { length: 11 },
                    (_, i) => new Date().getFullYear() - 5 + i
                  ).map((anio) => (
                    <option key={anio} value={anio}>
                      {anio}
                    </option>
                  ))}
                </select>
              </div>
              <span style={{ fontSize: "12.5px", color: "var(--text-muted)" }}>
                Moneda base: <strong>{monedaBase}</strong>
              </span>
            </div>
            <button
              type="button"
              onClick={() => {
                setMostrarFormPresupuesto(!mostrarFormPresupuesto);
                setConfirmandoPresupuesto(false);
              }}
              className="btn btn-primary"
            >
              {mostrarFormPresupuesto ? "Cerrar" : "+ Definir límite mensual"}
            </button>
          </div>

          {mostrarFormPresupuesto && (
            <form onSubmit={handleGuardarPresupuesto} style={{ ...cardStyle, border: "2px solid var(--emerald-primary)", display: "flex", flexDirection: "column", gap: "14px" }}>
              <h3 style={{ fontSize: "16px", fontWeight: 800 }}>Definir límite de gasto mensual</h3>
              <div style={{ display: "grid", gridTemplateColumns: "2fr 1fr 1fr", gap: "12px" }}>
                <div className="form-group">
                  <label className="form-label">Categoría o subcategoría de gasto</label>
                  <select
                    value={catPresupuestoId}
                    onChange={(e) => { setCatPresupuestoId(e.target.value); setConfirmandoPresupuesto(false); }}
                    className="form-select"
                    required
                  >
                    <option value="" disabled>Seleccionar...</option>
                    {categoriasGastoActivas.map((c) => (
                      <option key={c.id} value={c.id}>
                        {formatearRutaCategoria(c.id, arbol)}
                      </option>
                    ))}
                  </select>
                </div>
                <div className="form-group">
                  <label className="form-label">Límite ({monedaBase})</label>
                  <input
                    type="text"
                    inputMode="decimal"
                    value={limiteStr}
                    onChange={(e) => { setLimiteStr(normalizarMontoInput(e.target.value)); setConfirmandoPresupuesto(false); }}
                    placeholder="Ej. 60000,00"
                    className="form-input"
                    required
                  />
                </div>
                <div className="form-group">
                  <label className="form-label">Umbral de aviso (%)</label>
                  <input
                    type="number"
                    min={1}
                    max={99}
                    value={umbralStr}
                    onChange={(e) => { setUmbralStr(e.target.value); setConfirmandoPresupuesto(false); }}
                    className="form-input"
                    required
                  />
                </div>
              </div>

              {confirmandoPresupuesto ? (
                <div style={{ padding: "12px", borderRadius: "10px", backgroundColor: "#ECFDF5", border: "1px solid #A7F3D0", display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: "10px" }}>
                  <span style={{ fontSize: "13px", fontWeight: 600, color: "#065F46" }}>
                    ¿Confirmas fijar un límite de <strong>{formatearMonto(parseFloat(limiteStr.replace(",", ".")) || 0, monedaBase)}</strong> en{" "}
                    <strong>{formatearRutaCategoria(catPresupuestoId, arbol)}</strong> con aviso al <strong>{umbralStr}%</strong> desde {mesSeleccionado}?
                  </span>
                  <div style={{ display: "flex", gap: "8px" }}>
                    <button type="button" onClick={() => setConfirmandoPresupuesto(false)} className="btn btn-secondary">
                      Volver
                    </button>
                    <button type="submit" className="btn btn-primary">
                      Confirmar presupuesto
                    </button>
                  </div>
                </div>
              ) : (
                <div style={{ display: "flex", justifyContent: "flex-end", gap: "8px" }}>
                  <button type="button" onClick={() => setMostrarFormPresupuesto(false)} className="btn btn-secondary">
                    Cancelar
                  </button>
                  <button type="submit" className="btn btn-primary">
                    Guardar límite
                  </button>
                </div>
              )}
            </form>
          )}

          {presupuestoPorQuitar && (
            <div style={{ ...cardStyle, backgroundColor: "#FEF2F2", borderColor: "#FCA5A5", display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: "10px" }}>
              <span style={{ fontSize: "13px", fontWeight: 600, color: "#991B1B" }}>
                ¿Quitar el presupuesto de <strong>{presupuestoPorQuitar.ruta}</strong> a partir de {mesSeleccionado}? (Los meses anteriores conservarán su límite histórico).
              </span>
              <div style={{ display: "flex", gap: "8px" }}>
                <button type="button" onClick={() => setPresupuestoPorQuitar(null)} className="btn btn-secondary">Cancelar</button>
                <button
                  type="button"
                  className="btn btn-danger"
                  onClick={async () => {
                    await quitarPresupuestoMensual(presupuestoPorQuitar.id, mesSeleccionado);
                    setPresupuestoPorQuitar(null);
                    setVersionPresupuestos((v) => v + 1);
                    setAviso({ tipo: "exito", texto: "Presupuesto retirado para este mes y los siguientes." });
                  }}
                >
                  Confirmar
                </button>
              </div>
            </div>
          )}

          {esTauri && cargandoAvances ? (
            <div style={cardStyle}>
              Cargando presupuestos...
            </div>
          ) : esTauri && errorAvances ? (
            <div style={{ ...cardStyle, color: "#DC2626" }}>
              No se pudieron consultar los presupuestos: {errorAvances}
            </div>
          ) : avances.length === 0 ? (
            <div style={{ ...cardStyle, textAlign: "center", padding: "36px 20px" }}>
              <p style={{ fontSize: "14px", color: "var(--text-secondary)", marginBottom: "12px" }}>
                No tienes límites mensuales configurados para {mesSeleccionado}.
              </p>
              <button type="button" onClick={() => setMostrarFormPresupuesto(true)} className="btn btn-primary">
                + Definir mi primer presupuesto
              </button>
            </div>
          ) : (
            <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(320px, 1fr))", gap: "14px" }}>
              {avances.map((av) => {
                const monedaPre = av.presupuesto.moneda_base || monedaBase;
                const colorBarra =
                  av.estado === "excedido"
                    ? "#DC2626"
                    : av.estado === "cerca_del_limite"
                    ? "#D97706"
                    : "#059669";
                const ancho = Math.min(100, Math.max(0, av.porcentaje_redondeado ?? 0));

                return (
                  <div key={av.presupuesto.id} style={{ ...cardStyle, display: "flex", flexDirection: "column", gap: "12px" }}>
                    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: "8px" }}>
                      <div>
                        <div style={{ fontSize: "15.5px", fontWeight: 800 }}>{av.categoria_ruta}</div>
                        <div style={{ fontSize: "12px", color: "var(--text-secondary)", marginTop: "2px" }}>
                          Límite: <strong>{formatearMonto(av.presupuesto.monto_limite, monedaPre)}</strong> ({monedaPre}) · Aviso al {av.presupuesto.umbral_porcentaje}%
                        </div>
                      </div>
                      <span
                        style={{
                          fontSize: "11px",
                          fontWeight: 700,
                          padding: "3px 9px",
                          borderRadius: "10px",
                          backgroundColor:
                            av.estado === "excedido"
                              ? "#FEF2F2"
                              : av.estado === "cerca_del_limite"
                              ? "#FFFBEB"
                              : av.estado === "tasa_faltante"
                              ? "#F1F5F9"
                              : "#ECFDF5",
                          color:
                            av.estado === "excedido"
                              ? "#B91C1C"
                              : av.estado === "cerca_del_limite"
                              ? "#B45309"
                              : av.estado === "tasa_faltante"
                              ? "#475569"
                              : "#065F46",
                        }}
                      >
                        {av.estado === "excedido"
                          ? `Excedido por ${formatearMonto(av.monto_excedido, monedaPre)}`
                          : av.estado === "cerca_del_limite"
                          ? "Cerca del límite"
                          : av.estado === "tasa_faltante"
                          ? "Falta tasa de cambio"
                          : "En orden"}
                      </span>
                    </div>

                    {av.estado === "tasa_faltante" && av.tasa_faltante ? (
                      <div style={{ padding: "10px 12px", borderRadius: "8px", backgroundColor: "#FFFBEB", border: "1px solid #FDE68A", fontSize: "12.5px", color: "#92400E" }}>
                        No se puede calcular el avance porque falta registrar la tasa{" "}
                        <strong>{av.tasa_faltante.origen} → {av.tasa_faltante.destino}</strong> para la fecha{" "}
                        <strong>{av.tasa_faltante.fecha}</strong>.
                      </div>
                    ) : (
                      <>
                        <div style={{ width: "100%", height: "10px", borderRadius: "999px", backgroundColor: "#E2E8F0", overflow: "hidden" }}>
                          <div style={{ width: `${ancho}%`, height: "100%", backgroundColor: colorBarra, transition: "width 0.25s ease" }} />
                        </div>
                        <div style={{ display: "flex", justifyContent: "space-between", fontSize: "12.5px" }}>
                          <span>
                            Gastado: <strong>{formatearMonto(av.gastado ?? 0, monedaPre)}</strong>
                          </span>
                          <strong style={{ color: colorBarra }}>{av.porcentaje_redondeado}%</strong>
                        </div>
                      </>
                    )}

                    <div style={{ display: "flex", justifyContent: "flex-end", gap: "8px", borderTop: "1px solid var(--border-subtle)", paddingTop: "10px" }}>
                      <button
                        type="button"
                        className="btn btn-secondary"
                        style={{ fontSize: "11.5px", padding: "4px 10px" }}
                        onClick={() => {
                          setCatPresupuestoId(av.presupuesto.id_categoria);
                          setLimiteStr(av.presupuesto.monto_limite.toFixed(2).replace(".", ","));
                          setUmbralStr(String(av.presupuesto.umbral_porcentaje));
                          setMostrarFormPresupuesto(true);
                          setConfirmandoPresupuesto(false);
                        }}
                      >
                        Editar
                      </button>
                      <button
                        type="button"
                        className="btn btn-secondary"
                        style={{ fontSize: "11.5px", padding: "4px 10px", color: "#DC2626" }}
                        onClick={() => setPresupuestoPorQuitar({ id: av.presupuesto.id_categoria, ruta: av.categoria_ruta })}
                      >
                        Quitar
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      )}

      {/* SUBTAB 2: INFORME DE GASTO POR CATEGORÍA */}
      {subTab === "informe" && (
        <div style={{ display: "flex", flexDirection: "column", gap: "18px" }}>
          <div style={{ ...cardStyle, display: "flex", gap: "14px", alignItems: "flex-end", flexWrap: "wrap", justifyContent: "space-between" }}>
            <div style={{ display: "flex", gap: "12px", flexWrap: "wrap" }}>
              <div className="form-group" style={{ margin: 0 }}>
                <label className="form-label">Desde</label>
                <input type="date" value={fechaDesde} onChange={(e) => setFechaDesde(e.target.value)} className="form-input" />
              </div>
              <div className="form-group" style={{ margin: 0 }}>
                <label className="form-label">Hasta</label>
                <input type="date" value={fechaHasta} onChange={(e) => setFechaHasta(e.target.value)} className="form-input" />
              </div>
              <div className="form-group" style={{ margin: 0 }}>
                <label className="form-label">Cuenta</label>
                <select value={cuentaFiltroId} onChange={(e) => setCuentaFiltroId(e.target.value)} className="form-select" style={{ minWidth: "190px" }}>
                  <option value="">Todas las cuentas</option>
                  {cuentas.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.nombre} ({c.moneda})
                    </option>
                  ))}
                </select>
              </div>
            </div>
            <div style={{ textAlign: "right" }}>
              <div style={{ fontSize: "11px", fontWeight: 700, color: "var(--text-muted)" }}>TOTAL EN EL RANGO ({monedaBase})</div>
              <div style={{ fontSize: "20px", fontWeight: 800, color: "var(--text-primary)" }}>
                {totalInforme === null ? "Faltan tasas" : formatearMonto(totalInforme, monedaBase)}
              </div>
            </div>
          </div>

          {esTauri && cargandoInforme ? (
            <div style={cardStyle}>
              Cargando informe...
            </div>
          ) : esTauri && errorInforme ? (
            <div style={{ ...cardStyle, color: "#DC2626" }}>
              No se pudo consultar el informe: {errorInforme}
            </div>
          ) : informeFilas.length === 0 ? (
            <div style={{ ...cardStyle, textAlign: "center", padding: "36px 20px", color: "var(--text-secondary)" }}>
              No hay gastos registrados en el rango seleccionado.
            </div>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: "14px" }}>
              {/* Gráfica de barras por categoría con línea de límite de presupuesto (RF-INF-02) */}
              <div style={cardStyle}>
                <GraficaBarrasHorizontales
                  titulo={`Distribución de gastos por categoría (${monedaBase})`}
                  monedaPorDefecto={monedaBase}
                  seleccionadoId={categoriaGraficaId}
                  onSeleccionar={(id) =>
                    setCategoriaGraficaId((prev) => (prev === id ? null : id))
                  }
                  items={informeFilas.map((f) => ({
                    id: f.id_categoria,
                    etiqueta: f.nombre,
                    subetiqueta: f.archivada
                      ? "Archivada"
                      : f.subcategorias.length > 0
                      ? `${f.subcategorias.length} subcategoría(s)`
                      : undefined,
                    valor: f.total,
                    moneda: monedaBase,
                    limite: f.limite ?? null,
                    monedaLimite: f.moneda_limite ?? monedaBase,
                    color:
                      f.estado_presupuesto === "excedido"
                        ? "#DC2626"
                        : f.estado_presupuesto === "cerca_del_limite"
                        ? "#D97706"
                        : "#059669",
                    tasaFaltanteTexto: f.tasa_faltante
                      ? `Falta tasa ${f.tasa_faltante.origen} → ${f.tasa_faltante.destino} (${f.tasa_faltante.fecha})`
                      : null,
                  }))}
                />
              </div>

              {informeFilas
                .filter((f) => !categoriaGraficaId || f.id_categoria === categoriaGraficaId)
                .map((fila) => (
                <div key={fila.id_categoria} style={{ ...cardStyle, display: "flex", flexDirection: "column", gap: "10px" }}>
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: "8px" }}>
                    <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                      <strong style={{ fontSize: "15.5px" }}>{fila.nombre}</strong>
                      {fila.archivada && (
                        <span style={{ fontSize: "11px", padding: "2px 7px", borderRadius: "8px", backgroundColor: "#F1F5F9", color: "#64748B", fontWeight: 600 }}>
                          Archivada
                        </span>
                      )}
                      {fila.limite && fila.estado_presupuesto && (
                        <span
                          style={{
                            fontSize: "11px",
                            fontWeight: 700,
                            padding: "2px 8px",
                            borderRadius: "8px",
                            backgroundColor:
                              fila.estado_presupuesto === "excedido"
                                ? "#FEF2F2"
                                : fila.estado_presupuesto === "cerca_del_limite"
                                ? "#FFFBEB"
                                : "#ECFDF5",
                            color:
                              fila.estado_presupuesto === "excedido"
                                ? "#B91C1C"
                                : fila.estado_presupuesto === "cerca_del_limite"
                                ? "#B45309"
                                : "#065F46",
                          }}
                        >
                          Límite: {formatearMonto(fila.limite, fila.moneda_limite || monedaBase)}
                          {fila.porcentaje_presupuesto !== null && fila.porcentaje_presupuesto !== undefined
                            ? ` (${fila.porcentaje_presupuesto}%)`
                            : ""}
                        </span>
                      )}
                    </div>
                    <div style={{ fontSize: "16px", fontWeight: 800 }}>
                      {fila.tasa_faltante ? (
                        <span style={{ fontSize: "12.5px", color: "#B45309" }}>
                          Falta tasa {fila.tasa_faltante.origen} → {fila.tasa_faltante.destino} ({fila.tasa_faltante.fecha})
                        </span>
                      ) : (
                        formatearMonto(fila.total ?? 0, monedaBase)
                      )}
                    </div>
                  </div>

                  {fila.subcategorias.length > 0 && (
                    <div style={{ borderTop: "1px solid var(--border-subtle)", paddingTop: "8px", display: "flex", flexDirection: "column", gap: "6px" }}>
                      {fila.subcategorias.map((sub) => (
                        <div key={sub.id_categoria} style={{ display: "flex", justifyContent: "space-between", fontSize: "13px", color: "var(--text-secondary)", paddingLeft: "14px" }}>
                          <span>
                            › {sub.nombre} {sub.archivada ? "(Archivada)" : ""}
                          </span>
                          <strong>{formatearMonto(sub.total, monedaBase)}</strong>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* SUBTAB 3: GESTIÓN DE CATEGORÍAS Y SUBCATEGORÍAS */}
      {subTab === "categorias" && (
        <div style={{ display: "flex", flexDirection: "column", gap: "18px" }}>
          {hayDuplicadas && (
            <div style={{ ...cardStyle, backgroundColor: "#FFFBEB", borderColor: "#FCD34D", color: "#92400E", fontSize: "13px", fontWeight: 600 }}>
              Se detectaron categorías hermanas con el mismo nombre (posiblemente creadas sin conexión en distintos dispositivos). Te recomendamos archivar una de ellas.
            </div>
          )}

          <form onSubmit={handleCrearCategoria} style={{ ...cardStyle, display: "flex", flexDirection: "column", gap: "12px" }}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: "8px" }}>
              <h3 style={{ fontSize: "15.5px", fontWeight: 800 }}>Nueva categoría o subcategoría</h3>
              <div style={{ display: "flex", gap: "6px" }}>
                <button
                  type="button"
                  onClick={() => { setTipoGestion("gasto"); setPadreSeleccionadoId(""); }}
                  className={tipoGestion === "gasto" ? "btn btn-primary" : "btn btn-secondary"}
                  style={{ fontSize: "12px", padding: "5px 12px" }}
                >
                  De Gasto
                </button>
                <button
                  type="button"
                  onClick={() => { setTipoGestion("ingreso"); setPadreSeleccionadoId(""); }}
                  className={tipoGestion === "ingreso" ? "btn btn-primary" : "btn btn-secondary"}
                  style={{ fontSize: "12px", padding: "5px 12px" }}
                >
                  De Ingreso
                </button>
              </div>
            </div>

            <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr auto", gap: "10px", alignItems: "end" }}>
              <div className="form-group" style={{ margin: 0 }}>
                <label className="form-label">Categoría principal (opcional)</label>
                <select
                  value={padreSeleccionadoId}
                  onChange={(e) => setPadreSeleccionadoId(e.target.value)}
                  className="form-select"
                >
                  <option value="">Ninguna (crear categoría principal)</option>
                  {arbol
                    .filter((c) => c.tipo === tipoGestion && c.id_padre === null && !c.archivada)
                    .map((c) => (
                      <option key={c.id} value={c.id}>
                        Subcategoría de: {c.nombre}
                      </option>
                    ))}
                </select>
              </div>
              <div className="form-group" style={{ margin: 0 }}>
                <label className="form-label">Nombre</label>
                <input
                  type="text"
                  value={nuevoNombreCat}
                  onChange={(e) => setNuevoNombreCat(e.target.value)}
                  placeholder={padreSeleccionadoId ? "Ej. Mercado, Restaurantes, Delivery" : "Ej. Mascotas, Suscripciones"}
                  className="form-input"
                  required
                />
              </div>
              <button type="submit" className="btn btn-primary">
                + Agregar
              </button>
            </div>
          </form>

          <div style={{ ...cardStyle, display: "flex", flexDirection: "column", gap: "12px" }}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
              <h3 style={{ fontSize: "15.5px", fontWeight: 800 }}>
                Categorías de {tipoGestion === "gasto" ? "Gasto" : "Ingreso"}
              </h3>
              <label style={{ display: "flex", alignItems: "center", gap: "6px", fontSize: "12.5px", color: "var(--text-secondary)", cursor: "pointer" }}>
                <input type="checkbox" checked={mostrarArchivadas} onChange={(e) => setMostrarArchivadas(e.target.checked)} />
                <span>Mostrar archivadas</span>
              </label>
            </div>

            <div style={{ display: "flex", flexDirection: "column", gap: "10px" }}>
              {raicesTipoActual.map((raiz) => {
                const hijas = arbol.filter((c) => c.id_padre === raiz.id && (mostrarArchivadas || !c.archivada));
                return (
                  <div key={raiz.id} style={{ border: "1px solid var(--border-subtle)", borderRadius: "10px", padding: "12px 14px", backgroundColor: raiz.archivada ? "#F8FAFC" : "#FFFFFF" }}>
                    <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px", flexWrap: "wrap" }}>
                      {renombrandoId === raiz.id ? (
                        <div style={{ display: "flex", gap: "6px", alignItems: "center", flex: 1 }}>
                          <input
                            type="text"
                            value={renombrandoTexto}
                            onChange={(e) => setRenombrandoTexto(e.target.value)}
                            className="form-input"
                            style={{ maxWidth: "240px", padding: "4px 8px" }}
                          />
                          <button type="button" onClick={() => handleRenombrar(raiz.id)} className="btn btn-primary" style={{ fontSize: "12px", padding: "4px 10px" }}>Guardar</button>
                          <button type="button" onClick={() => setRenombrandoId(null)} className="btn btn-secondary" style={{ fontSize: "12px", padding: "4px 10px" }}>Cancelar</button>
                        </div>
                      ) : (
                        <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                          <strong style={{ fontSize: "14px" }}>{raiz.nombre}</strong>
                          {raiz.archivada && <span style={{ fontSize: "11px", color: "#64748B", backgroundColor: "#E2E8F0", padding: "1px 7px", borderRadius: "8px" }}>Archivada</span>}
                          {raiz.hermana_duplicada && <span style={{ fontSize: "11px", color: "#B45309", backgroundColor: "#FEF3C7", padding: "1px 7px", borderRadius: "8px", fontWeight: 700 }}>Duplicada</span>}
                        </div>
                      )}

                      {!raiz.archivada && renombrandoId !== raiz.id && (
                        <div style={{ display: "flex", gap: "6px", alignItems: "center", flexWrap: "wrap" }}>
                          {catPorArchivar?.id === raiz.id ? (
                            <>
                              <span style={{ fontSize: "11.5px", fontWeight: 600, color: "#92400E" }}>¿Archivar?</span>
                              <button
                                type="button"
                                className="btn btn-primary"
                                style={{ fontSize: "11.5px", padding: "3px 8px" }}
                                onClick={async () => {
                                  await archivarCategoria(raiz.id);
                                  setCatPorArchivar(null);
                                  await cargarArbol();
                                  await onCategoriasActualizadas?.();
                                  setAviso({ tipo: "exito", texto: `Categoría "${raiz.nombre}" archivada.` });
                                }}
                              >
                                Confirmar archivo
                              </button>
                              <button type="button" className="btn btn-secondary" style={{ fontSize: "11.5px", padding: "3px 8px" }} onClick={() => setCatPorArchivar(null)}>
                                Cancelar
                              </button>
                            </>
                          ) : catPorEliminar?.id === raiz.id ? (
                            <>
                              <span style={{ fontSize: "11.5px", fontWeight: 600, color: "#991B1B" }}>¿Eliminar?</span>
                              <button
                                type="button"
                                className="btn btn-danger"
                                style={{ fontSize: "11.5px", padding: "3px 8px" }}
                                onClick={async () => {
                                  setCatPorEliminar(null);
                                  await handleIntentarEliminar(raiz);
                                }}
                              >
                                Confirmar
                              </button>
                              <button type="button" className="btn btn-secondary" style={{ fontSize: "11.5px", padding: "3px 8px" }} onClick={() => setCatPorEliminar(null)}>
                                Cancelar
                              </button>
                            </>
                          ) : (
                            <>
                              <button type="button" className="btn btn-secondary" style={{ fontSize: "11.5px", padding: "3px 8px" }} onClick={() => { setRenombrandoId(raiz.id); setRenombrandoTexto(raiz.nombre); setCatPorArchivar(null); setCatPorEliminar(null); }}>
                                Renombrar
                              </button>
                              <button type="button" className="btn btn-secondary" style={{ fontSize: "11.5px", padding: "3px 8px" }} onClick={() => { setCatPorArchivar(raiz); setCatPorEliminar(null); }}>
                                Archivar
                              </button>
                              {!raiz.de_fabrica && (
                                <button type="button" className="btn btn-secondary" style={{ fontSize: "11.5px", padding: "3px 8px", color: "#DC2626" }} onClick={() => { setCatPorEliminar(raiz); setCatPorArchivar(null); }}>
                                  Eliminar
                                </button>
                              )}
                            </>
                          )}
                        </div>
                      )}
                    </div>

                    {hijas.length > 0 && (
                      <div style={{ marginTop: "10px", paddingLeft: "16px", display: "flex", flexDirection: "column", gap: "6px" }}>
                        {hijas.map((sub) => (
                          <div key={sub.id} style={{ ...rowStyle, padding: "7px 12px", backgroundColor: sub.archivada ? "#F8FAFC" : "var(--surface-hover)" }}>
                            {renombrandoId === sub.id ? (
                              <div style={{ display: "flex", gap: "6px", alignItems: "center", flex: 1 }}>
                                <input
                                  type="text"
                                  value={renombrandoTexto}
                                  onChange={(e) => setRenombrandoTexto(e.target.value)}
                                  className="form-input"
                                  style={{ maxWidth: "220px", padding: "4px 8px" }}
                                />
                                <button type="button" onClick={() => handleRenombrar(sub.id)} className="btn btn-primary" style={{ fontSize: "11.5px", padding: "3px 8px" }}>Guardar</button>
                                <button type="button" onClick={() => setRenombrandoId(null)} className="btn btn-secondary" style={{ fontSize: "11.5px", padding: "3px 8px" }}>Cancelar</button>
                              </div>
                            ) : (
                              <div style={{ display: "flex", alignItems: "center", gap: "8px", fontSize: "13px" }}>
                                <span>› <strong>{sub.nombre}</strong></span>
                                {sub.archivada && <span style={{ fontSize: "10.5px", color: "#64748B", backgroundColor: "#E2E8F0", padding: "1px 6px", borderRadius: "8px" }}>Archivada</span>}
                                {sub.hermana_duplicada && <span style={{ fontSize: "10.5px", color: "#B45309", backgroundColor: "#FEF3C7", padding: "1px 6px", borderRadius: "8px", fontWeight: 700 }}>Duplicada</span>}
                              </div>
                            )}

                            {!sub.archivada && renombrandoId !== sub.id && (
                              <div style={{ display: "flex", gap: "6px", alignItems: "center", flexWrap: "wrap" }}>
                                {catPorArchivar?.id === sub.id ? (
                                  <>
                                    <span style={{ fontSize: "11px", fontWeight: 600, color: "#92400E" }}>¿Archivar?</span>
                                    <button
                                      type="button"
                                      className="btn btn-primary"
                                      style={{ fontSize: "11px", padding: "2px 8px" }}
                                      onClick={async () => {
                                        await archivarCategoria(sub.id);
                                        setCatPorArchivar(null);
                                        await cargarArbol();
                                        await onCategoriasActualizadas?.();
                                        setAviso({ tipo: "exito", texto: `Subcategoría "${sub.nombre}" archivada.` });
                                      }}
                                    >
                                      Confirmar archivo
                                    </button>
                                    <button type="button" className="btn btn-secondary" style={{ fontSize: "11px", padding: "2px 8px" }} onClick={() => setCatPorArchivar(null)}>
                                      Cancelar
                                    </button>
                                  </>
                                ) : catPorEliminar?.id === sub.id ? (
                                  <>
                                    <span style={{ fontSize: "11px", fontWeight: 600, color: "#991B1B" }}>¿Eliminar?</span>
                                    <button
                                      type="button"
                                      className="btn btn-danger"
                                      style={{ fontSize: "11px", padding: "2px 8px" }}
                                      onClick={async () => {
                                        setCatPorEliminar(null);
                                        await handleIntentarEliminar(sub);
                                      }}
                                    >
                                      Confirmar
                                    </button>
                                    <button type="button" className="btn btn-secondary" style={{ fontSize: "11px", padding: "2px 8px" }} onClick={() => setCatPorEliminar(null)}>
                                      Cancelar
                                    </button>
                                  </>
                                ) : (
                                  <>
                                    <button type="button" className="btn btn-secondary" style={{ fontSize: "11px", padding: "2px 8px" }} onClick={() => { setRenombrandoId(sub.id); setRenombrandoTexto(sub.nombre); setCatPorArchivar(null); setCatPorEliminar(null); }}>
                                      Renombrar
                                    </button>
                                    <button type="button" className="btn btn-secondary" style={{ fontSize: "11px", padding: "2px 8px" }} onClick={() => { setCatPorArchivar(sub); setCatPorEliminar(null); }}>
                                      Archivar
                                    </button>
                                    <button type="button" className="btn btn-secondary" style={{ fontSize: "11px", padding: "2px 8px", color: "#DC2626" }} onClick={() => { setCatPorEliminar(sub); setCatPorArchivar(null); }}>
                                      Eliminar
                                    </button>
                                  </>
                                )}
                              </div>
                            )}
                          </div>
                        ))}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
