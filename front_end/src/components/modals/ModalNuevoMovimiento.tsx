"use client";

import React, { useState, useEffect } from "react";
import { MovimientoItem } from "./ModalCorregirMovimiento";
import {
  CategoriaNodo,
  SugerenciaCategoriaResultado,
  formatearRutaCategoria,
  listarCategoriasArbol,
  sugerirCategoriaLocal,
} from "../../services/presupuestosService";
import SelectorEmoji from "../ui/SelectorEmoji";
import {
  CATEGORIAS_GASTO,
  CATEGORIAS_INGRESO,
  ICONOS_CATEGORIAS,
  SIMBOLOS_MONEDA,
  formatearMonto,
  normalizarMontoInput,
  completarDecimalesOnBlur,
} from "../../utils/formato";

export interface EntradaMovimientoForm {
  id_cuenta: string;
  tipo: "gasto" | "ingreso";
  monto: string;
  fecha: string;
  categoria: string;
  categoria_nombre?: string;
  nota: string;
  esNuevaCategoria?: boolean;
}

export interface ErrorValidacion {
  campo: string;
  mensaje: string;
}

interface ModalNuevoMovimientoProps {
  isOpen: boolean;
  onClose: () => void;
  cuenta: {
    id: string;
    nombre: string;
    moneda: string;
    saldo_actual_num: number;
  };
  tipoInicial?: "gasto" | "ingreso";
  categoriasGasto?: string[];
  categoriasIngreso?: string[];
  movimientosPorCuenta?: Record<string, MovimientoItem[]>;
  onCrearCategoria?: (entrada: { nombre: string; tipo: "gasto" | "ingreso" }) => Promise<boolean>;
  onSubmit: (entrada: EntradaMovimientoForm) => Promise<boolean>;
  errorExterno?: ErrorValidacion | null;
}

export default function ModalNuevoMovimiento({
  isOpen,
  onClose,
  cuenta,
  tipoInicial = "gasto",
  categoriasGasto = CATEGORIAS_GASTO,
  categoriasIngreso = CATEGORIAS_INGRESO,
  movimientosPorCuenta = {},
  onCrearCategoria,
  onSubmit,
  errorExterno,
}: ModalNuevoMovimientoProps) {
  const [tipo, setTipo] = useState<"gasto" | "ingreso">(tipoInicial);
  const [monto, setMonto] = useState("");
  const [fecha, setFecha] = useState("");
  const [categoria, setCategoria] = useState("");
  const [arbolCategorias, setArbolCategorias] = useState<CategoriaNodo[]>([]);
  const [sugerencia, setSugerencia] = useState<SugerenciaCategoriaResultado | null>(null);
  const [usuarioEligioManual, setUsuarioEligioManual] = useState(false);
  const [mostrarCrearCategoria, setMostrarCrearCategoria] = useState(false);
  const [nombreNuevaCategoria, setNombreNuevaCategoria] = useState("");
  const [emojiNuevaCategoria, setEmojiNuevaCategoria] = useState("🛒");
  const [guardandoCategoria, setGuardandoCategoria] = useState(false);
  const [nota, setNota] = useState("");
  const [confirmaNegativo, setConfirmaNegativo] = useState(false);
  const [confirmando, setConfirmando] = useState(false);
  const [cargando, setCargando] = useState(false);
  const [errorActivo, setErrorActivo] = useState<ErrorValidacion | null>(null);

  const listaActual = tipo === "gasto" ? categoriasGasto : categoriasIngreso;

  const construirOpcionesSelect = (
    arbol: CategoriaNodo[],
    tipoActual: "gasto" | "ingreso",
    planas: string[]
  ): Array<{ value: string; label: string }> => {
    const activas = arbol.filter((c) => c.tipo === tipoActual && !c.archivada);
    const opciones: Array<{ value: string; label: string }> = [];
    const nombresEnArbol = new Set<string>();

    // Ordenar mostrando cada categoría raíz seguida de sus subcategorías activas
    const raices = activas.filter((c) => !c.id_padre);
    const huerfanas = activas.filter(
      (c) => c.id_padre && !raices.some((r) => r.id === c.id_padre)
    );

    for (const raiz of raices) {
      const rutaRaiz = formatearRutaCategoria(raiz.id, arbol);
      opciones.push({ value: raiz.id, label: rutaRaiz });
      nombresEnArbol.add(raiz.nombre.trim().toLowerCase());
      nombresEnArbol.add(rutaRaiz.trim().toLowerCase());

      const hijas = activas.filter((c) => c.id_padre === raiz.id);
      for (const hija of hijas) {
        const rutaHija = formatearRutaCategoria(hija.id, arbol);
        opciones.push({ value: hija.id, label: rutaHija });
        nombresEnArbol.add(hija.nombre.trim().toLowerCase());
        nombresEnArbol.add(rutaHija.trim().toLowerCase());
      }
    }

    for (const h of huerfanas) {
      const ruta = formatearRutaCategoria(h.id, arbol);
      opciones.push({ value: h.id, label: ruta });
      nombresEnArbol.add(h.nombre.trim().toLowerCase());
      nombresEnArbol.add(ruta.trim().toLowerCase());
    }

    // Fallback para categorías planas no presentes aún en el árbol
    for (const nombre of planas) {
      const norm = nombre.trim().toLowerCase();
      if (norm && !nombresEnArbol.has(norm)) {
        opciones.push({ value: nombre, label: nombre });
        nombresEnArbol.add(norm);
      }
    }

    return opciones;
  };

  useEffect(() => {
    if (isOpen) {
      setFecha(new Date().toISOString().split("T")[0]);
      setTipo(tipoInicial);
      setMonto("");
      const lista = tipoInicial === "gasto" ? categoriasGasto : categoriasIngreso;
      setCategoria(lista[0] || "");
      setMostrarCrearCategoria(false);
      setNombreNuevaCategoria("");
      setEmojiNuevaCategoria(tipoInicial === "gasto" ? "🛒" : "💼");
      setNota("");
      setConfirmaNegativo(false);
      setConfirmando(false);
      setSugerencia(null);
      setUsuarioEligioManual(false);
      setErrorActivo(null);
      listarCategoriasArbol(categoriasGasto, categoriasIngreso)
        .then((arbol) => {
          setArbolCategorias(arbol);
          const opciones = construirOpcionesSelect(arbol, tipoInicial, lista);
          if (opciones.length > 0) {
            setCategoria(opciones[0].value);
          }
        })
        .catch(() => {});
    }
  }, [isOpen]);

  // Sugerencia automática de categoría al escribir el concepto de un gasto manual
  useEffect(() => {
    if (!isOpen || tipo !== "gasto") {
      setSugerencia(null);
      return;
    }
    const texto = nota.trim();
    if (!texto) {
      setSugerencia(null);
      return;
    }
    let cancelado = false;
    const timer = setTimeout(async () => {
      try {
        const res = await sugerirCategoriaLocal(texto, movimientosPorCuenta, arbolCategorias);
        if (cancelado) return;
        setSugerencia(res);
        if (res && !usuarioEligioManual) {
          const existePorId = arbolCategorias.some(
            (c) => c.id === res.id_categoria && c.tipo === "gasto" && !c.archivada
          );
          setCategoria(existePorId ? res.id_categoria : res.nombre_completo);
        }
      } catch {}
    }, 120);
    return () => {
      cancelado = true;
      clearTimeout(timer);
    };
  }, [nota, tipo, isOpen, movimientosPorCuenta, arbolCategorias, usuarioEligioManual]);

  useEffect(() => {
    if (errorExterno) setErrorActivo(errorExterno);
  }, [errorExterno]);

  if (!isOpen) return null;

  const handleCambiarTipo = (nuevoTipo: "gasto" | "ingreso") => {
    setTipo(nuevoTipo);
    setMostrarCrearCategoria(false);
    setNombreNuevaCategoria("");
    setEmojiNuevaCategoria(nuevoTipo === "gasto" ? "🛒" : "💼");
    const lista = nuevoTipo === "gasto" ? categoriasGasto : categoriasIngreso;
    const opciones = construirOpcionesSelect(arbolCategorias, nuevoTipo, lista);
    setCategoria(opciones[0]?.value || lista[0] || "");
    setErrorActivo(null);
  };

  const handleCrearCategoriaDirecta = async () => {
    const nombreLimpio = nombreNuevaCategoria.trim();
    if (!nombreLimpio) {
      setErrorActivo({ campo: "categoria", mensaje: "Ingresa el nombre de la categoría." });
      return;
    }

    const tieneEmojiAlInicio = /\p{Extended_Pictographic}/u.test(nombreLimpio.slice(0, 4));
    const nombreFinal = (emojiNuevaCategoria && !tieneEmojiAlInicio) ? `${emojiNuevaCategoria} ${nombreLimpio}` : nombreLimpio;

    setGuardandoCategoria(true);
    setErrorActivo(null);
    try {
      if (onCrearCategoria) {
        await onCrearCategoria({ nombre: nombreFinal, tipo });
      }
      const nuevoArbol = await listarCategoriasArbol(
        tipo === "gasto" ? [...categoriasGasto, nombreFinal] : categoriasGasto,
        tipo === "ingreso" ? [...categoriasIngreso, nombreFinal] : categoriasIngreso
      );
      setArbolCategorias(nuevoArbol);
      const creada = nuevoArbol.find(
        (c) => c.tipo === tipo && !c.id_padre && c.nombre.trim().toLowerCase() === nombreFinal.trim().toLowerCase()
      );
      setCategoria(creada ? creada.id : nombreFinal);
      setUsuarioEligioManual(true);
      setNombreNuevaCategoria("");
      setMostrarCrearCategoria(false);
    } catch (err: any) {
      setErrorActivo({
        campo: "categoria",
        mensaje: err?.mensaje || (typeof err === "string" ? err : "Error al crear la categoría."),
      });
    } finally {
      setGuardandoCategoria(false);
    }
  };

  const montoNum = parseFloat(monto.trim().replace(",", ".")) || 0;
  const saldoProyectado =
    tipo === "gasto" ? cuenta.saldo_actual_num - montoNum : cuenta.saldo_actual_num + montoNum;
  const dejaraSaldoNegativo = tipo === "gasto" && montoNum > 0 && saldoProyectado < 0;
  const tieneError = (campo: string) => errorActivo?.campo === campo;
  const categoriasActuales = listaActual;
  const simbolo = SIMBOLOS_MONEDA[cuenta.moneda] || cuenta.moneda;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setErrorActivo(null);

    const montoFinal = completarDecimalesOnBlur(monto);
    const montoFinalNum = Number(montoFinal.replace(",", "."));

    if (isNaN(montoFinalNum) || montoFinalNum <= 0) {
      return setErrorActivo({ campo: "monto", mensaje: "El monto debe ser mayor que 0." });
    }
    const hoy = new Date().toISOString().split("T")[0];
    if (!fecha) {
      return setErrorActivo({ campo: "fecha", mensaje: "Selecciona una fecha válida." });
    }
    if (fecha > hoy) {
      return setErrorActivo({
        campo: "fecha",
        mensaje: `No se permiten movimientos con fechas futuras (${fecha} es posterior a hoy ${hoy}).`,
      });
    }

    let categoriaFinal = categoria;
    if (mostrarCrearCategoria && nombreNuevaCategoria.trim()) {
      const nombreLimpio = nombreNuevaCategoria.trim();
      const tieneEmojiAlInicio = /\p{Extended_Pictographic}/u.test(nombreLimpio.slice(0, 4));
      const nombreConEmoji = (emojiNuevaCategoria && !tieneEmojiAlInicio) ? `${emojiNuevaCategoria} ${nombreLimpio}` : nombreLimpio;
      try {
        if (onCrearCategoria) {
          await onCrearCategoria({ nombre: nombreConEmoji, tipo });
        }
        categoriaFinal = nombreConEmoji;
        setCategoria(nombreConEmoji);
        setMostrarCrearCategoria(false);
        setNombreNuevaCategoria("");
      } catch (err: any) {
        return setErrorActivo({
          campo: "categoria",
          mensaje: err?.mensaje || (typeof err === "string" ? err : "Error al crear la categoría."),
        });
      }
    }

    if (!categoriaFinal || !categoriaFinal.trim() || categoriaFinal === "__crear_nueva__") {
      return setErrorActivo({ campo: "categoria", mensaje: "Selecciona o ingresa una categoría." });
    }

    if (dejaraSaldoNegativo && !confirmaNegativo) {
      return setErrorActivo({
        campo: "general",
        mensaje: "Confirma la advertencia de saldo negativo antes de continuar.",
      });
    }

    if (!confirmando) {
      setConfirmando(true);
      return;
    }

    setCargando(true);
    try {
      const nodoSeleccionado = arbolCategorias.find(
        (c) =>
          c.id === categoriaFinal.trim() ||
          formatearRutaCategoria(c.id, arbolCategorias) === categoriaFinal.trim()
      );
      const valorEnviar = nodoSeleccionado ? nodoSeleccionado.id : categoriaFinal.trim();
      const nombreVisible = nodoSeleccionado
        ? formatearRutaCategoria(nodoSeleccionado.id, arbolCategorias)
        : categoriaFinal.trim();

      const exito = await onSubmit({
        id_cuenta: cuenta.id,
        tipo,
        monto: montoFinal.trim(),
        fecha,
        categoria: valorEnviar,
        categoria_nombre: nombreVisible,
        nota: nota.trim(),
      });
      if (exito) onClose();
      else setConfirmando(false);
    } catch (err: any) {
      setConfirmando(false);
      setErrorActivo({
        campo: err?.campo || "fecha",
        mensaje: err?.mensaje || (typeof err === "string" ? err : "Error al registrar el movimiento."),
      });
    } finally {
      setCargando(false);
    }
  };

  return (
    <div
      className="modal-overlay"
      onMouseDown={(e) => e.target === e.currentTarget && onClose()}
    >
      <div className="modal-card">
        <div className="modal-header">
          <div>
            <h3 className="modal-title">
              {tipo === "gasto" ? "Registrar Gasto" : "Registrar Ingreso"}
            </h3>
            <p className="modal-subtitle">
              Cuenta: <strong>{cuenta.nombre}</strong> · Moneda: {cuenta.moneda}
            </p>
          </div>
          <button onClick={onClose} className="btn-close" title="Cerrar">✕</button>
        </div>

        <div className="tab-grid">
          <button
            type="button"
            onClick={() => handleCambiarTipo("gasto")}
            className={`tab-btn ${tipo === "gasto" ? "active-expense" : ""}`}
          >
            Gasto (Salida)
          </button>
          <button
            type="button"
            onClick={() => handleCambiarTipo("ingreso")}
            className={`tab-btn ${tipo === "ingreso" ? "active-income" : ""}`}
          >
            Ingreso (Entrada)
          </button>
        </div>

        <form onSubmit={handleSubmit}>
          <div className="modal-body">
            {tieneError("general") && (
              <div className="alert-box">{errorActivo?.mensaje}</div>
            )}

            <div className="form-group">
              <label className="form-label">
                Monto del {tipo === "gasto" ? "Gasto" : "Ingreso"}
              </label>
              <div className="input-addon-group">
                <span className="input-addon">{simbolo}</span>
                <input
                  type="text"
                  inputMode="decimal"
                  value={monto}
                  onChange={(e) => {
                    setMonto(normalizarMontoInput(e.target.value));
                    if (tieneError("monto")) setErrorActivo(null);
                  }}
                  onFocus={(e) => e.target.select()}
                  onBlur={() => setMonto((prev) => (prev ? completarDecimalesOnBlur(prev) : ""))}
                  placeholder="0,00"
                  className={`form-input ${tieneError("monto") ? "input-error" : ""}`}
                  disabled={cargando}
                  autoFocus
                />
              </div>
              <span className="helper-text">
                Escribe el monto directamente (ej. 50 o 1250,50)
              </span>
              {tieneError("monto") && <span className="error-text">{errorActivo?.mensaje}</span>}
            </div>

            {dejaraSaldoNegativo && (
              <div className="warning-box">
                <div style={{ display: "flex", alignItems: "center", gap: "6px" }}>
                  <span>⚠️</span>
                  <strong>Atención: Esta cuenta quedará en saldo negativo</strong>
                </div>
                <p>
                  Este gasto dejará la cuenta en{" "}
                  <strong>{formatearMonto(saldoProyectado, cuenta.moneda)}</strong> (saldo
                  actual: {formatearMonto(cuenta.saldo_actual_num, cuenta.moneda)}).
                </p>
                <label style={{ display: "flex", alignItems: "center", gap: "8px", fontWeight: 600, cursor: "pointer" }}>
                  <input
                    type="checkbox"
                    checked={confirmaNegativo}
                    onChange={(e) => setConfirmaNegativo(e.target.checked)}
                  />
                  <span>Entiendo y deseo registrar el gasto de todas formas</span>
                </label>
              </div>
            )}

            <div className="form-group">
              <label className="form-label">Fecha</label>
              <input
                type="date"
                max={new Date().toISOString().split("T")[0]}
                value={fecha}
                onChange={(e) => {
                  setFecha(e.target.value);
                  if (tieneError("fecha")) setErrorActivo(null);
                }}
                className={`form-input ${tieneError("fecha") ? "input-error" : ""}`}
                disabled={cargando}
              />
              {tieneError("fecha") && <span className="error-text">{errorActivo?.mensaje}</span>}
            </div>

            <div className="form-group">
              <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: "6px" }}>
                <label className="form-label" style={{ marginBottom: 0 }}>Categoría</label>
                {!mostrarCrearCategoria && (
                  <button
                    type="button"
                    onClick={() => {
                      setMostrarCrearCategoria(true);
                      setNombreNuevaCategoria("");
                      if (tieneError("categoria")) setErrorActivo(null);
                    }}
                    className="btn-link"
                    style={{ fontSize: "12.5px", fontWeight: 600, color: "var(--emerald-primary)", cursor: "pointer" }}
                  >
                    + Nueva categoría
                  </button>
                )}
              </div>

              {mostrarCrearCategoria && (
                <div style={{
                  padding: "10px 12px",
                  borderRadius: "8px",
                  background: "rgba(16, 185, 129, 0.08)",
                  border: "1px solid rgba(16, 185, 129, 0.25)",
                  marginBottom: "10px",
                }}>
                  <div style={{ fontSize: "12px", fontWeight: 600, marginBottom: "6px" }}>
                    Crear nueva categoría de {tipo === "gasto" ? "Gasto" : "Ingreso"}:
                  </div>
                  <div style={{ display: "flex", gap: "8px", alignItems: "center" }}>
                    <SelectorEmoji
                      emojiSeleccionado={emojiNuevaCategoria}
                      onSeleccionarEmoji={setEmojiNuevaCategoria}
                      tipo={tipo}
                    />
                    <input
                      type="text"
                      value={nombreNuevaCategoria}
                      onChange={(e) => {
                        setNombreNuevaCategoria(e.target.value);
                        if (tieneError("categoria")) setErrorActivo(null);
                      }}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") {
                          e.preventDefault();
                          handleCrearCategoriaDirecta();
                        }
                      }}
                      placeholder="Ej. Gimnasio, Freelance..."
                      className={`form-input ${tieneError("categoria") ? "input-error" : ""}`}
                      disabled={guardandoCategoria || cargando}
                      autoFocus
                      style={{ flex: 1 }}
                    />
                    <button
                      type="button"
                      onClick={handleCrearCategoriaDirecta}
                      className="btn btn-primary"
                      style={{ padding: "6px 14px", fontSize: "13px", whiteSpace: "nowrap" }}
                      disabled={guardandoCategoria || !nombreNuevaCategoria.trim() || cargando}
                    >
                      {guardandoCategoria ? "Guardando..." : "Guardar categoría"}
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        setMostrarCrearCategoria(false);
                        setNombreNuevaCategoria("");
                        if (tieneError("categoria")) setErrorActivo(null);
                      }}
                      className="btn btn-secondary"
                      style={{ padding: "6px 10px", fontSize: "13px" }}
                      disabled={guardandoCategoria || cargando}
                    >
                      Cancelar
                    </button>
                  </div>
                  {tieneError("categoria") && (
                    <span className="error-text" style={{ marginTop: "4px", display: "block" }}>
                      {errorActivo?.mensaje}
                    </span>
                  )}
                </div>
              )}

              <select
                value={categoria}
                onChange={(e) => {
                  if (e.target.value === "__crear_nueva__") {
                    setMostrarCrearCategoria(true);
                    setNombreNuevaCategoria("");
                  } else {
                    setCategoria(e.target.value);
                    setUsuarioEligioManual(true);
                    if (tieneError("categoria")) setErrorActivo(null);
                  }
                }}
                className={`form-select ${tieneError("categoria") && !mostrarCrearCategoria ? "input-error" : ""}`}
                disabled={cargando || guardandoCategoria}
              >
                {(() => {
                  const opciones = construirOpcionesSelect(arbolCategorias, tipo, categoriasActuales);
                  return opciones.map((op) => {
                    const yaTieneEmoji = /\p{Extended_Pictographic}/u.test(op.label.slice(0, 4));
                    const textoVisual = yaTieneEmoji
                      ? op.label
                      : `${ICONOS_CATEGORIAS[op.label] || "🏷️"} ${op.label}`;
                    return (
                      <option key={op.value} value={op.value}>
                        {textoVisual}
                      </option>
                    );
                  });
                })()}
                <option value="__crear_nueva__">➕ + Crear nueva categoría...</option>
              </select>
              {sugerencia && tipo === "gasto" && (
                <div
                  style={{
                    marginTop: "6px",
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    gap: "8px",
                    padding: "6px 10px",
                    borderRadius: "8px",
                    backgroundColor: "#EFF6FF",
                    border: "1px solid #BFDBFE",
                    fontSize: "12px",
                    color: "#1E40AF",
                  }}
                >
                  <span>
                    <strong>Sugerida:</strong> {sugerencia.nombre_completo} · <em>{sugerencia.motivo}</em>
                  </span>
                  {categoria !== sugerencia.id_categoria && categoria !== sugerencia.nombre_completo && (
                    <button
                      type="button"
                      onClick={() => {
                        const existePorId = arbolCategorias.some(
                          (c) => c.id === sugerencia.id_categoria && c.tipo === "gasto" && !c.archivada
                        );
                        setCategoria(existePorId ? sugerencia.id_categoria : sugerencia.nombre_completo);
                        setUsuarioEligioManual(false);
                      }}
                      style={{
                        background: "none",
                        border: "none",
                        color: "#1D4ED8",
                        fontWeight: 700,
                        cursor: "pointer",
                        textDecoration: "underline",
                        fontSize: "11.5px",
                      }}
                    >
                      Usar
                    </button>
                  )}
                </div>
              )}
              {tieneError("categoria") && !mostrarCrearCategoria && (
                <span className="error-text">{errorActivo?.mensaje}</span>
              )}
            </div>

            <div className="form-group">
              <label className="form-label">Nota / Concepto (Opcional)</label>
              <input
                type="text"
                value={nota}
                onChange={(e) => setNota(e.target.value)}
                placeholder="Ej. Compra en supermercado, Pago quincenal"
                className="form-input"
                disabled={cargando}
              />
            </div>
          </div>

          <div className="modal-footer" style={{ flexDirection: confirmando ? "column" : "row", alignItems: confirmando ? "stretch" : "center", gap: "10px" }}>
            {confirmando ? (
              <>
                <div
                  style={{
                    fontSize: "12.5px",
                    fontWeight: 600,
                    color: tipo === "gasto" ? "#991B1B" : "#065F46",
                    backgroundColor: tipo === "gasto" ? "#FEF2F2" : "#ECFDF5",
                    padding: "10px 12px",
                    borderRadius: "8px",
                    border: `1px solid ${tipo === "gasto" ? "#FCA5A5" : "#A7F3D0"}`,
                  }}
                >
                  ¿Confirmas registrar este <strong>{tipo}</strong> de{" "}
                  <strong>
                    {simbolo} {completarDecimalesOnBlur(monto)}
                  </strong>{" "}
                  en <strong>{cuenta.nombre}</strong> ({formatearRutaCategoria(categoria, arbolCategorias)})?
                </div>
                <div style={{ display: "flex", justifyContent: "flex-end", gap: "8px" }}>
                  <button type="button" onClick={() => setConfirmando(false)} className="btn btn-secondary" disabled={cargando}>
                    Volver
                  </button>
                  <button
                    type="submit"
                    className={`btn ${tipo === "gasto" ? "btn-danger" : "btn-primary"}`}
                    disabled={cargando}
                  >
                    {cargando ? "Guardando..." : tipo === "gasto" ? "Confirmar gasto" : "Confirmar ingreso"}
                  </button>
                </div>
              </>
            ) : (
              <>
                <button type="button" onClick={onClose} className="btn btn-secondary" disabled={cargando}>
                  Cancelar
                </button>
                <button
                  type="submit"
                  className={`btn ${tipo === "gasto" ? "btn-danger" : "btn-primary"}`}
                  disabled={cargando}
                >
                  {cargando ? "Guardando..." : tipo === "gasto" ? "Guardar Gasto" : "Guardar Ingreso"}
                </button>
              </>
            )}
          </div>
        </form>
      </div>
    </div>
  );
}
