"use client";

import { useState, useEffect, useMemo } from "react";
import { Tarjeta, Boton, EstadoVacio, BannerAviso } from "../../components/ui";
import { GraficaBarrasAgrupadas } from "../../components/charts";
import {
  consultarEvolucionMensual,
  EvolucionMensualResultado,
  formatearMesCorto,
  obtenerRangoUltimos12Meses,
} from "../../services/informesService";
import { CuentaItem } from "../cuentas/ListaCuentas";
import { MovimientoItem } from "../../components/modals/ModalCorregirMovimiento";
import { TasaCambioItem } from "../../types/tasas";
import { formatearMonto } from "../../utils/formato";

interface VistaEvolucionMensualProps {
  monedaBase: string;
  cuentas: CuentaItem[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
}

export default function VistaEvolucionMensual({
  monedaBase,
  cuentas,
  movimientosPorCuenta,
  tasas,
}: VistaEvolucionMensualProps) {
  const rangoInicial = useMemo(() => obtenerRangoUltimos12Meses(), []);
  const [mesInicio, setMesInicio] = useState(rangoInicial.mesInicio);
  const [mesFin, setMesFin] = useState(rangoInicial.mesFin);
  const [cuentaFiltroId, setCuentaFiltroId] = useState("");
  const [datos, setDatos] = useState<EvolucionMensualResultado | null>(null);
  const [cargando, setCargando] = useState(false);
  const [errorConsulta, setErrorConsulta] = useState<string | null>(null);

  useEffect(() => {
    let cancelado = false;

    const consultar = async () => {
      setErrorConsulta(null);
      setDatos(null);

      if (!mesInicio || !mesFin) {
        setCargando(false);
        setErrorConsulta("Debes seleccionar un mes inicial y uno final.");
        return;
      }

      if (mesInicio > mesFin) {
        setCargando(false);
        setErrorConsulta("El mes inicial no puede ser posterior al mes final.");
        return;
      }

      setCargando(true);
      try {
        const res = await consultarEvolucionMensual({
          mesInicio,
          mesFin,
          idCuentaFiltro: cuentaFiltroId || undefined,
          monedaBase,
          cuentas,
          movimientosPorCuenta,
          tasas,
        });
        if (!cancelado) setDatos(res);
      } catch (error: unknown) {
        if (!cancelado) {
          setErrorConsulta(
            error instanceof Error ? error.message : "No se pudo consultar la evolución mensual."
          );
        }
      } finally {
        if (!cancelado) setCargando(false);
      }
    };

    void consultar();
    return () => {
      cancelado = true;
    };
  }, [mesInicio, mesFin, cuentaFiltroId, monedaBase, cuentas, movimientosPorCuenta, tasas]);

  const puntos = datos?.puntos || [];
  const hayActividad = puntos.some(
    (p) =>
      p.tasas_faltantes.length > 0 ||
      (p.ingresos ?? 0) > 0 ||
      (p.gastos ?? 0) > 0
  );

  const resumenTotales = useMemo(() => {
    const completos = puntos.filter((p) => p.tasas_faltantes.length === 0);
    const ingresos = completos.reduce((s, p) => s + (p.ingresos ?? 0), 0);
    const gastos = completos.reduce((s, p) => s + (p.gastos ?? 0), 0);
    return {
      ingresos: Math.round(ingresos * 100) / 100,
      gastos: Math.round(gastos * 100) / 100,
      neto: Math.round((ingresos - gastos) * 100) / 100,
      incompletos: puntos.length - completos.length,
    };
  }, [puntos]);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "18px" }}>
      <div className="hero-section">
        <div>
          <h1 className="hero-title">Evolución Mensual</h1>
          <p className="hero-subtitle">
            Ingresos, gastos y resultado neto de cada mes en {monedaBase} (valorados con la tasa de cada fecha).
          </p>
        </div>
        <Boton
          variante="secundario"
          tamano="sm"
          onClick={() => {
            const r = obtenerRangoUltimos12Meses();
            setMesInicio(r.mesInicio);
            setMesFin(r.mesFin);
            setCuentaFiltroId("");
          }}
        >
          Últimos 12 meses
        </Boton>
      </div>

      {errorConsulta && <BannerAviso tipo="error" texto={errorConsulta} autoOcultarMs={0} />}

      {/* Filtros */}
      <Tarjeta compacta style={{ display: "flex", gap: "12px", flexWrap: "wrap", alignItems: "flex-end", justifyContent: "space-between" }}>
        <div style={{ display: "flex", gap: "10px", flexWrap: "wrap" }}>
          <div className="form-group" style={{ margin: 0 }}>
            <label className="form-label">Desde</label>
            <input
              type="month"
              value={mesInicio}
              onChange={(e) => setMesInicio(e.target.value)}
              className="form-input"
              style={{ width: "150px" }}
            />
          </div>
          <div className="form-group" style={{ margin: 0 }}>
            <label className="form-label">Hasta</label>
            <input
              type="month"
              value={mesFin}
              onChange={(e) => setMesFin(e.target.value)}
              className="form-input"
              style={{ width: "150px" }}
            />
          </div>
          <div className="form-group" style={{ margin: 0 }}>
            <label className="form-label">Cuenta</label>
            <select
              value={cuentaFiltroId}
              onChange={(e) => setCuentaFiltroId(e.target.value)}
              className="form-select"
              style={{ minWidth: "170px" }}
            >
              <option value="">Todas las cuentas</option>
              {cuentas.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.nombre} ({c.moneda})
                </option>
              ))}
            </select>
          </div>
        </div>

        <div style={{ display: "flex", gap: "16px", flexWrap: "wrap", alignItems: "center" }}>
          <div>
            <div style={{ fontSize: "10.5px", fontWeight: 700, color: "var(--text-muted)" }}>INGRESOS</div>
            <div style={{ fontSize: "15px", fontWeight: 800, color: "#059669" }}>
              {formatearMonto(resumenTotales.ingresos, monedaBase)}
            </div>
          </div>
          <div>
            <div style={{ fontSize: "10.5px", fontWeight: 700, color: "var(--text-muted)" }}>GASTOS</div>
            <div style={{ fontSize: "15px", fontWeight: 800, color: "#DC2626" }}>
              {formatearMonto(resumenTotales.gastos, monedaBase)}
            </div>
          </div>
          <div>
            <div style={{ fontSize: "10.5px", fontWeight: 700, color: "var(--text-muted)" }}>RESULTADO NETO</div>
            <div style={{ fontSize: "15px", fontWeight: 800, color: resumenTotales.neto >= 0 ? "#065F46" : "#991B1B" }}>
              {formatearMonto(resumenTotales.neto, monedaBase)}
            </div>
          </div>
        </div>
      </Tarjeta>

      {cargando ? (
        <EstadoVacio
          mensaje="Calculando evolución mensual..."
          submensaje="Estamos consultando los ingresos, gastos y resultado neto del período."
        />
      ) : errorConsulta ? (
        <EstadoVacio
          mensaje="No se pudo mostrar la evolución mensual."
          submensaje="Revisa el rango seleccionado o vuelve a intentarlo."
        />
      ) : !hayActividad ? (
        <EstadoVacio
          mensaje="No hay ingresos ni gastos registrados en el rango seleccionado."
          submensaje="Registra movimientos en tus cuentas o amplía el rango de fechas para ver la comparativa mensual."
        />
      ) : (
        <>
          <Tarjeta>
            <GraficaBarrasAgrupadas puntos={puntos} monedaBase={monedaBase} />
          </Tarjeta>

          {/* Tabla de valores exactos (RNF-20, responsive desde 360px) */}
          <Tarjeta style={{ display: "flex", flexDirection: "column", gap: "10px" }}>
            <h3 style={{ fontSize: "15px", fontWeight: 800, margin: 0 }}>
              Detalle exacto por mes ({monedaBase})
            </h3>
            <div style={{ width: "100%", overflowX: "auto" }}>
              <table style={{ width: "100%", borderCollapse: "collapse", fontSize: "12.5px", minWidth: "320px" }}>
                <thead>
                  <tr style={{ borderBottom: "1px solid var(--border-subtle)", textAlign: "left" }}>
                    <th style={{ padding: "8px 6px" }}>Mes</th>
                    <th style={{ padding: "8px 6px", textAlign: "right" }}>Ingresos</th>
                    <th style={{ padding: "8px 6px", textAlign: "right" }}>Gastos</th>
                    <th style={{ padding: "8px 6px", textAlign: "right" }}>Neto</th>
                  </tr>
                </thead>
                <tbody>
                  {puntos.map((p) => {
                    const sinTasa = p.tasas_faltantes.length > 0;
                    return (
                      <tr key={p.mes} style={{ borderBottom: "1px solid var(--border-subtle)" }}>
                        <td style={{ padding: "8px 6px", fontWeight: 700, whiteSpace: "nowrap" }}>
                          {formatearMesCorto(p.mes)}
                        </td>
                        {sinTasa ? (
                          <td colSpan={3} style={{ padding: "8px 6px", textAlign: "right", color: "#B45309", fontWeight: 600 }}>
                            ⚠ Falta tasa:{" "}
                            {p.tasas_faltantes
                              .map((t) => `${t.moneda_origen} → ${t.moneda_destino} (${t.fecha})`)
                              .join(", ")}
                          </td>
                        ) : (
                          <>
                            <td style={{ padding: "8px 6px", textAlign: "right", color: "#059669", fontWeight: 600, whiteSpace: "nowrap" }}>
                              {formatearMonto(p.ingresos ?? 0, monedaBase)}
                            </td>
                            <td style={{ padding: "8px 6px", textAlign: "right", color: "#DC2626", fontWeight: 600, whiteSpace: "nowrap" }}>
                              {formatearMonto(p.gastos ?? 0, monedaBase)}
                            </td>
                            <td
                              style={{
                                padding: "8px 6px",
                                textAlign: "right",
                                fontWeight: 800,
                                whiteSpace: "nowrap",
                                color: (p.neto ?? 0) >= 0 ? "#065F46" : "#991B1B",
                              }}
                            >
                              {formatearMonto(p.neto ?? 0, monedaBase)}
                            </td>
                          </>
                        )}
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          </Tarjeta>
        </>
      )}
    </div>
  );
}
