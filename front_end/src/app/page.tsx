"use client";

import { useState, useEffect, useCallback } from "react";
import Navbar from "../components/Navbar";
import SubtotalesGrid from "../components/SubtotalesGrid";
import ListaCuentas from "../components/ListaCuentas";
import ModalNuevaCuenta from "../components/ModalNuevaCuenta";
import DetalleCuenta from "../components/DetalleCuenta";
import VistaPatrimonio from "../components/VistaPatrimonio";
import VistaPresupuestos from "../components/VistaPresupuestos";
import VistaTasas from "../components/VistaTasas";
import VistaComunidad from "../components/VistaComunidad";
import VistaRespaldo from "../components/VistaRespaldo";
import ModalAuth from "../components/ModalAuth";
import { useAuth } from "../context/AuthContext";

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
import { formatearMonto } from "../utils/formato";

export default function HomePage() {
  const [tabActivo, setTabActivo] = useState<"cuentas" | "patrimonio" | "presupuestos" | "tasas" | "comunidad" | "respaldo">("cuentas");

  // Estado global de sesión y última exportación (useAuth)
  const {
    usuario,
    setUsuario,
    servidorOffline,
    setServidorOffline,
    avisoSesion,
    setAvisoSesion,
    cerrarSesion,
  } = useAuth();
  const [modalAuth, setModalAuth] = useState(false);
  const [modoAuth, setModoAuth] = useState<"login" | "registro">("login");
  const [sincronizandoGlobal, setSincronizandoGlobal] = useState(false);
  const [avisoGlobal, setAvisoGlobal] = useState<{ tipo: "exito" | "error"; texto: string } | null>(null);
  const [avisosPresupuesto, setAvisosPresupuesto] = useState<AvisoCrucePresupuesto[]>([]);

  // Hook desacoplado de cuentas, movimientos y categorías locales del dispositivo (INV-16 / RES-02)
  const {
    cuentas,
    subtotales,
    saldosIniciales,
    movimientosPorCuenta,
    categoriasGasto,
    categoriasIngreso,
    errorValidacion,
    setErrorValidacion,
    vista,
    setVista,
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

  // Estado de Tasas y Patrimonio Consolidado (Entrega 4)
  const [fechaConsultaPatrimonio, setFechaConsultaPatrimonio] = useState<string>(obtenerFechaHoyISO());
  const [monedaBaseActual, setMonedaBaseActual] = useState<string>("USD");
  const [monedasDisponibles, setMonedasDisponibles] = useState<MonedaItem[]>([]);
  const [tasasHistorial, setTasasHistorial] = useState<TasaCambioItem[]>([]);
  const [patrimonioData, setPatrimonioData] = useState<ResumenPatrimonioData | null>(null);
  const [filtroParHistorial, setFiltroParHistorial] = useState<{ origen?: string; destino?: string } | null>(null);

  // Modales adicionales
  const [modalNuevaCuenta, setModalNuevaCuenta] = useState(false);

  // Carga inicial de catálogo de monedas y tasas
  const cargarMonedasYBase = useCallback(async () => {
    try {
      const lista = await listarMonedas();
      const base = await obtenerMonedaBase();
      setMonedasDisponibles(lista);
      setMonedaBaseActual(base);
    } catch (e) {
      console.error("Error al cargar monedas:", e);
    }
  }, []);

  const cargarTasas = useCallback(async () => {
    try {
      const lista = await listarHistorialTasas();
      setTasasHistorial(lista);
    } catch (e) {
      console.error("Error al cargar tasas:", e);
    }
  }, []);

  const actualizarPatrimonio = useCallback(async () => {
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

      const res = await consultarPatrimonio(fechaConsultaPatrimonio, cuentasSimples);
      setPatrimonioData(res);
    } catch (e) {
      console.error("Error al consultar patrimonio:", e);
    }
  }, [cuentas, saldosIniciales, movimientosPorCuenta, fechaConsultaPatrimonio]);

  // Carga inicial de datos locales del dispositivo y sincronización automática entre dispositivos si hay destino configurado
  useEffect(() => {
    cargarCuentasTauri();
    cargarCategoriasTauri();
    cargarMonedasYBase();
    cargarTasas();

    obtenerConfiguracionSync()
      .then((cfg) => {
        if (cfg?.configurado) {
          return sincronizarTodosLosDestinos().then(() => {
            cargarCuentasTauri();
            cargarCategoriasTauri();
            cargarMonedasYBase();
            cargarTasas();
          });
        }
      })
      .catch(() => {});
  }, [cargarCuentasTauri, cargarCategoriasTauri, cargarMonedasYBase, cargarTasas]);

  // Sincronización automática inicial de grupos si hay sesión activa al abrir
  useEffect(() => {
    if (!usuario || servidorOffline) return;
    sincronizarCambios()
      .then(() => cargarCuentasTauri())
      .catch((e: any) => {
        if (e?.message?.includes("venció")) {
          setUsuario(null);
        }
      });
  }, [usuario?.id, servidorOffline, cargarCuentasTauri, setUsuario]);

  // Sincronización global: todos los destinos locales (carpetas/Git) + gastos compartidos de grupos
  const handleSincronizacionGlobal = useCallback(async () => {
    setSincronizandoGlobal(true);
    setAvisoGlobal(null);
    const partesResumen: string[] = [];
    const errores: string[] = [];

    try {
      const resDestinos = await sincronizarTodosLosDestinos();
      if (resDestinos.destinos_exitosos > 0) {
        partesResumen.push(
          `${resDestinos.destinos_exitosos} destino(s): ${resDestinos.total_enviados} enviados, ${resDestinos.total_recibidos} recibidos`
        );
      }
      if (resDestinos.destinos_fallidos.length > 0) {
        errores.push(
          resDestinos.destinos_fallidos.map((f) => `${f.alias}: ${f.motivo}`).join(" · ")
        );
      }
    } catch {}

    if (usuario && !servidorOffline) {
      try {
        const resGrupos = await sincronizarCambios();
        const cambiosGrupos =
          resGrupos.operaciones_offline_despachadas + resGrupos.eventos_aplicados;
        partesResumen.push(
          cambiosGrupos > 0
            ? `Grupos: ${cambiosGrupos} actualización(es)`
            : "Grupos al día"
        );
      } catch (e: any) {
        if (e?.message?.includes("venció")) {
          setUsuario(null);
          setAvisoSesion("Tu sesión venció, inicia sesión de nuevo");
        } else {
          errores.push(e?.message || "No se pudieron sincronizar los grupos.");
        }
      }
    }

    await Promise.all([
      cargarCuentasTauri(),
      cargarCategoriasTauri(),
      cargarMonedasYBase(),
      cargarTasas(),
    ]);

    if (errores.length > 0 && partesResumen.length === 0) {
      setAvisoGlobal({ tipo: "error", texto: errores.join(" · ") });
    } else if (partesResumen.length > 0) {
      setAvisoGlobal({
        tipo: "exito",
        texto: `Sincronización global completada (${partesResumen.join(" · ")}).${
          errores.length > 0 ? ` Avisos: ${errores.join(" · ")}` : ""
        }`,
      });
    } else {
      setAvisoGlobal({
        tipo: "exito",
        texto: "Todo está al día. Configura destinos en Respaldo o inicia sesión para sincronizar grupos.",
      });
    }
    setSincronizandoGlobal(false);
  }, [
    usuario,
    servidorOffline,
    cargarCuentasTauri,
    cargarCategoriasTauri,
    cargarMonedasYBase,
    cargarTasas,
    setUsuario,
    setAvisoSesion,
  ]);

  // Verificación continua de conectividad y sincronización automática al reconectar o cada 5 minutos (Sección 2.4)
  useEffect(() => {
    let enCurso = false;

    const chequearConectividadYSincronizar = async (forzarSync = false) => {
      if (enCurso) return;
      enCurso = true;
      try {
        const activo = await verificarEstadoServidor();
        let reconectado = false;
        setServidorOffline((prevOffline) => {
          if (prevOffline && activo) reconectado = true;
          return !activo;
        });

        if (activo && usuario && (reconectado || forzarSync)) {
          try {
            await sincronizarCambios();
            await cargarCuentasTauri();
          } catch (err: any) {
            if (err?.message?.includes("venció")) {
              setUsuario(null);
              setAvisoSesion("Tu sesión venció, inicia sesión de nuevo");
            }
          }
        }
      } finally {
        enCurso = false;
      }
    };

    const intervaloPing = setInterval(() => chequearConectividadYSincronizar(false), 4000);
    const intervaloSync = setInterval(() => chequearConectividadYSincronizar(true), 5 * 60 * 1000);
    const alVolverRed = () => chequearConectividadYSincronizar(true);
    window.addEventListener("online", alVolverRed);

    return () => {
      clearInterval(intervaloPing);
      clearInterval(intervaloSync);
      window.removeEventListener("online", alVolverRed);
    };
  }, [usuario, cargarCuentasTauri]);

  useEffect(() => {
    if (tabActivo === "patrimonio") {
      actualizarPatrimonio();
    }
  }, [tabActivo, fechaConsultaPatrimonio, monedaBaseActual, cuentas, actualizarPatrimonio]);

  // Handlers de tasas
  const handleCambiarMonedaBase = async (nuevaBase: string) => {
    try {
      await cambiarMonedaBase(nuevaBase);
      setMonedaBaseActual(nuevaBase);
      await actualizarPatrimonio();
    } catch (err: any) {
      setAvisoSesion(err?.message || "Error al cambiar moneda base.");
    }
  };

  const handleGuardarTasa = async (entrada: EntradaRegistroTasa) => {
    await registrarTasa(entrada);
    await cargarTasas();
    await actualizarPatrimonio();
  };

  const handleEliminarTasa = async (idTasa: string) => {
    await eliminarTasa(idTasa);
    await cargarTasas();
    await actualizarPatrimonio();
  };

  const handleCrearMoneda = async (entrada: EntradaCrearMoneda) => {
    await crearMonedaPropia(entrada);
    await cargarMonedasYBase();
    await actualizarPatrimonio();
  };

  return (
    <div className="app-wrapper">
      <Navbar
        tabActivo={tabActivo}
        onCambiarTab={(tab) => {
          setTabActivo(tab);
          if (tab === "cuentas") {
            setVista("cuentas");
            setCuentaSeleccionadaId(null);
          }
        }}
        onNavigateHome={() => {
          setTabActivo("cuentas");
          setVista("cuentas");
          setCuentaSeleccionadaId(null);
          cargarCuentasTauri();
          cargarCategoriasTauri();
        }}
        usuario={usuario}
        onOpenAuth={(modo) => {
          setModoAuth(modo);
          setModalAuth(true);
        }}
        onCerrarSesion={async () => {
          await cerrarSesion();
          setTabActivo("cuentas");
          setVista("cuentas");
          setCuentaSeleccionadaId(null);
          setFiltroParHistorial(null);
        }}
        servidorOffline={servidorOffline}
        onSincronizacionGlobal={handleSincronizacionGlobal}
        sincronizandoGlobal={sincronizandoGlobal}
      />

      <main className="app-main">
        {avisoGlobal && (
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              padding: "10px 16px",
              marginBottom: "14px",
              borderRadius: "10px",
              fontSize: "13px",
              fontWeight: 600,
              backgroundColor: avisoGlobal.tipo === "exito" ? "#ECFDF5" : "#FEF2F2",
              color: avisoGlobal.tipo === "exito" ? "#065F46" : "#991B1B",
              border: `1px solid ${avisoGlobal.tipo === "exito" ? "#A7F3D0" : "#FCA5A5"}`,
            }}
          >
            <span>{avisoGlobal.texto}</span>
            <button
              type="button"
              onClick={() => setAvisoGlobal(null)}
              style={{ background: "none", border: "none", fontWeight: 700, cursor: "pointer", color: "inherit" }}
            >
              ✕
            </button>
          </div>
        )}
        {avisosPresupuesto.length > 0 && (
          <div
            style={{
              position: "fixed",
              top: "78px",
              right: "20px",
              zIndex: 90,
              width: "min(440px, calc(100vw - 32px))",
              display: "flex",
              flexDirection: "column",
              gap: "8px",
            }}
          >
            {avisosPresupuesto.map((av, idx) => (
              <div
                key={`${av.categoria_ruta}-${av.estado}-${idx}`}
                style={{
                  display: "flex",
                  alignItems: "flex-start",
                  justifyContent: "space-between",
                  gap: "12px",
                  padding: "12px 16px",
                  borderRadius: "12px",
                  fontSize: "13px",
                  fontWeight: 600,
                  boxShadow: "0 10px 25px rgba(15, 23, 42, 0.14)",
                  backgroundColor: av.estado === "excedido" ? "#FEF2F2" : "#FFFBEB",
                  color: av.estado === "excedido" ? "#991B1B" : "#92400E",
                  border: `1px solid ${av.estado === "excedido" ? "#FCA5A5" : "#FCD34D"}`,
                }}
              >
                <span>
                  {av.estado === "excedido"
                    ? `Presupuesto excedido en ${av.categoria_ruta}: llevas ${formatearMonto(av.gastado, av.moneda)} de ${formatearMonto(av.limite, av.moneda)} (excedido por ${formatearMonto(av.monto_excedido, av.moneda)}).`
                    : `Cerca del límite en ${av.categoria_ruta}: alcanzaste el ${av.porcentaje}% (${formatearMonto(av.gastado, av.moneda)} de ${formatearMonto(av.limite, av.moneda)}).`}
                </span>
                <button
                  type="button"
                  onClick={() => setAvisosPresupuesto((prev) => prev.filter((_, i) => i !== idx))}
                  style={{ background: "none", border: "none", fontWeight: 700, cursor: "pointer", color: "inherit", flexShrink: 0 }}
                  title="Cerrar aviso"
                >
                  ✕
                </button>
              </div>
            ))}
          </div>
        )}
        {/* Aviso no bloqueante de sesión vencida o servidor desconectado (RNF-17) */}
        {(avisoSesion || servidorOffline) && (
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              padding: "10px 16px",
              marginBottom: "18px",
              borderRadius: "10px",
              fontSize: "13px",
              fontWeight: 500,
              backgroundColor: avisoSesion ? "#FEF2F2" : "#FFFBEB",
              color: avisoSesion ? "#B91C1C" : "#92400E",
              border: `1px solid ${avisoSesion ? "#FCA5A5" : "#FDE68A"}`,
            }}
          >
            <span>
              {avisoSesion || "Sin conexión con el servidor. Tu libro personal sigue funcionando normalmente."}
            </span>
            {avisoSesion && (
              <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
                {avisoSesion.includes("venció") && (
                  <button
                    type="button"
                    onClick={() => {
                      setAvisoSesion(null);
                      setModoAuth("login");
                      setModalAuth(true);
                    }}
                    style={{
                      background: "none",
                      border: "none",
                      color: "#B91C1C",
                      fontWeight: 700,
                      cursor: "pointer",
                      textDecoration: "underline",
                    }}
                  >
                    Iniciar sesión
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => setAvisoSesion(null)}
                  style={{
                    background: "none",
                    border: "none",
                    color: "#B91C1C",
                    fontWeight: 700,
                    cursor: "pointer",
                  }}
                  title="Cerrar aviso"
                >
                  ✕
                </button>
              </div>
            )}
          </div>
        )}

        {/* TAB 1: MIS CUENTAS Y MOVIMIENTOS */}
        {tabActivo === "cuentas" && (
          vista === "cuentas" ? (
            <>
              <div className="hero-section">
                <div>
                  <h1 className="hero-title">Tu dinero, en orden.</h1>
                  <p className="hero-subtitle">Todas tus cuentas en un solo lugar, sin mezclar monedas.</p>
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: "12px", flexWrap: "wrap" }}>
                  <div className="security-pill">
                    <span>Solo en este dispositivo</span>
                  </div>
                  <button
                    onClick={() => setModalNuevaCuenta(true)}
                    className="btn btn-primary"
                    style={{ padding: "9px 18px", fontSize: "13px" }}
                  >
                    <span style={{ fontSize: "15px", fontWeight: 700 }}>+</span>
                    <span>Nueva cuenta</span>
                  </button>
                </div>
              </div>

              <SubtotalesGrid subtotales={subtotales} />

              <ListaCuentas
                cuentas={cuentas}
                onCrearPrimeraCuenta={() => setModalNuevaCuenta(true)}
                onSeleccionarCuenta={abrirDetalleCuenta}
              />
            </>
          ) : (
            cuentaActivaDetalle && (
              <DetalleCuenta
                cuenta={cuentaActivaDetalle}
                categoriasGasto={categoriasGasto}
                categoriasIngreso={categoriasIngreso}
                movimientosPorCuenta={movimientosPorCuenta}
                onCrearCategoria={handleCrearCategoria}
                onVolver={() => {
                  setVista("cuentas");
                  setCuentaSeleccionadaId(null);
                  cargarCuentasTauri();
                  cargarCategoriasTauri();
                }}
                onRegistrarMovimiento={async (m) => {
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
                        categoria: m.categoria,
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
                }}
                onCorregirMovimiento={handleCorregirMovimiento}
              />
            )
          )
        )}

        {/* TAB 2: PATRIMONIO CONSOLIDADO */}
        {tabActivo === "patrimonio" && (
          patrimonioData ? (
            <VistaPatrimonio
              data={patrimonioData}
              monedasDisponibles={monedasDisponibles}
              monedaBaseActual={monedaBaseActual}
              fechaConsulta={fechaConsultaPatrimonio}
              onCambiarFecha={(f) => setFechaConsultaPatrimonio(f)}
              onCambiarMonedaBase={handleCambiarMonedaBase}
              onGuardarTasa={handleGuardarTasa}
              onIrATasas={(origen, destino) => {
                if (origen && destino) setFiltroParHistorial({ origen, destino });
                setTabActivo("tasas");
              }}
              onOpenCrearMoneda={() => setTabActivo("tasas")}
            />
          ) : (
            <div style={{ padding: "40px", textAlign: "center", color: "var(--text-muted)" }}>
              Cargando valuación de patrimonio...
            </div>
          )
        )}

        {/* TAB 2B: PRESUPUESTOS, INFORMES Y CATEGORÍAS (ENTREGA 9) */}
        {tabActivo === "presupuestos" && (
          <VistaPresupuestos
            monedaBase={monedaBaseActual}
            cuentas={cuentas}
            movimientosPorCuenta={movimientosPorCuenta}
            tasas={tasasHistorial}
            categoriasGasto={categoriasGasto}
            categoriasIngreso={categoriasIngreso}
            onCategoriasActualizadas={async () => {
              await cargarCategoriasTauri();
            }}
          />
        )}

        {/* TAB 3: TASAS DE CAMBIO E HISTORIAL */}
        {tabActivo === "tasas" && (
          <VistaTasas
            tasas={tasasHistorial}
            monedas={monedasDisponibles}
            filtroPar={filtroParHistorial}
            onRegistrarTasa={handleGuardarTasa}
            onEliminarTasa={handleEliminarTasa}
            onCrearMoneda={handleCrearMoneda}
          />
        )}

        {/* TAB 4: GRUPOS, AMIGOS Y GASTOS COMPARTIDOS (ENTREGAS 6 Y 7) */}
        {tabActivo === "comunidad" && (
          <VistaComunidad
            key={usuario?.id || "anon"}
            usuario={usuario}
            monedas={monedasDisponibles}
            cuentasPersonales={cuentas}
            servidorOffline={servidorOffline}
            onSolicitarLogin={() => {
              setModoAuth("login");
              setModalAuth(true);
            }}
            onSesionVencida={(msg) => {
              setUsuario(null);
              setAvisoSesion(msg || "Tu sesión venció, inicia sesión de nuevo");
            }}
          />
        )}

        {/* TAB 5: RESPALDO Y SINCRONIZACIÓN ENTRE DISPOSITIVOS (ENTREGA 8) */}
        {tabActivo === "respaldo" && (
          <VistaRespaldo
            onLibroActualizado={async () => {
              await Promise.all([
                cargarCuentasTauri(),
                cargarCategoriasTauri(),
                cargarMonedasYBase(),
                cargarTasas(),
              ]);
            }}
          />
        )}
      </main>

      <footer className="app-footer">
        <div style={{ display: "flex", alignItems: "center", gap: "8px", fontWeight: 500 }}>
          <span>Datos guardados localmente</span>
          <span style={{ color: "var(--border-subtle)" }}>•</span>
          <span style={{ color: "var(--text-muted)" }}>Sin nube. Siempre tuyos.</span>
        </div>
      </footer>

      {/* Modales */}
      <ModalNuevaCuenta
        isOpen={modalNuevaCuenta}
        onClose={() => {
          setModalNuevaCuenta(false);
          setErrorValidacion(null);
        }}
        onSubmit={async (e) => {
          const ok = await handleCrearCuenta(e);
          if (ok) setModalNuevaCuenta(false);
          return ok;
        }}
        errorExterno={errorValidacion}
      />

      <ModalAuth
        isOpen={modalAuth}
        modoInicial={modoAuth}
        onClose={() => setModalAuth(false)}
        onLoginExitoso={(u) => {
          setUsuario(u);
          setTabActivo("cuentas");
          setVista("cuentas");
          setCuentaSeleccionadaId(null);
          setFiltroParHistorial(null);
          setAvisoSesion(null);
          verificarEstadoServidor().then((activo) => {
            setServidorOffline(!activo);
            if (activo) {
              sincronizarCambios()
                .then(() => cargarCuentasTauri())
                .catch(() => {});
            }
          });
        }}
      />
    </div>
  );
}
