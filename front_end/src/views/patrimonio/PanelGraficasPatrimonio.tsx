"use client";

import { useState, useEffect, useMemo } from "react";
import { Tarjeta, Boton, BannerAviso, EstadoVacio } from "../../components/ui";
import {
  GraficaBarrasHorizontales,
  GraficaLineaEvolucion,
  ItemBarraHorizontal,
} from "../../components/charts";
import {
  consultarEvolucionPatrimonio,
  EvolucionPatrimonioResultado,
  formatearMesCorto,
  obtenerRangoUltimos12Meses,
} from "../../services/informesService";
import { ResumenPatrimonioData } from "../../types/tasas";
import { CuentaItem } from "../cuentas/ListaCuentas";
import { MovimientoItem } from "../../components/modals/ModalCorregirMovimiento";
import { TasaCambioItem } from "../../types/tasas";
import { formatearMonto } from "../../utils/formato";

interface PanelGraficasPatrimonioProps {
  patrimonioData: ResumenPatrimonioData;
  monedaBase: string;
  cuentas: CuentaItem[];
  saldosIniciales: Record<string, number>;
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  tasas: TasaCambioItem[];
}

export default function PanelGraficasPatrimonio({
  patrimonioData,
  monedaBase,
  cuentas,
  saldosIniciales,
  movimientosPorCuenta,
  tasas,
}: PanelGraficasPatrimonioProps) {
  const rangoInicial = useMemo(() => obtenerRangoUltimos12Meses(), []);
  const [modoComposicion, setModoComposicion] = useState<"cuenta" | "moneda">("cuenta");
  const [mesInicio, setMesInicio] = useState(rangoInicial.mesInicio);
  const [mesFin, setMesFin] = useState(rangoInicial.mesFin);
  const [cuentaFiltroId, setCuentaFiltroId] = useState("");
  const [evolucion, setEvolucion] = useState<EvolucionPatrimonioResultado | null>(null);
  const [cargando, setCargando] = useState(true);
  const [mostrarTabla, setMostrarTabla] = useState(false);
  const [errorConsulta, setErrorConsulta] = useState<string | null>(null);

  useEffect(() => {
    let cancelado = false;

    const consultar = async () => {
      setErrorConsulta(null);
      setEvolucion(null);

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
        const resultado = await consultarEvolucionPatrimonio({
          mesInicio,
          mesFin,
          idCuentaFiltro: cuentaFiltroId || undefined,
          monedaBase,
          cuentas,
          saldosIniciales,
          movimientosPorCuenta,
          tasas,
        });
        if (!cancelado) setEvolucion(resultado);
      } catch (error: unknown) {
        if (!cancelado) {
          setErrorConsulta(
            error instanceof Error
              ? error.message
              : "No se pudo consultar la evolución del patrimonio."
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
  }, [mesInicio, mesFin, cuentaFiltroId, monedaBase, cuentas, saldosIniciales, movimientosPorCuenta, tasas]);

  const itemsComposicion: ItemBarraHorizontal[] = useMemo(() => {
    if (modoComposicion === "cuenta" && evolucion?.composicion_por_cuenta) {
      return evolucion.composicion_por_cuenta.map((cuenta) => ({
        id: cuenta.id,
        etiqueta: cuenta.nombre,
        subetiqueta: cuenta.moneda_original,
        valor: cuenta.valor_base,
        moneda: evolucion.moneda_base,
        tasaFaltanteTexto: cuenta.tasas_faltantes.length
          ? cuenta.tasas_faltantes
            .map((falta) => `${falta.moneda_origen} → ${falta.moneda_destino} (${falta.fecha})`)
            .join(", ")
          : null,
      }));
    }

    if (modoComposicion === "moneda" && evolucion?.composicion_por_moneda) {
      return evolucion.composicion_por_moneda.map((moneda) => ({
        id: moneda.moneda,
        etiqueta: moneda.moneda,
        valor: moneda.valor_base,
        moneda: evolucion.moneda_base,
        tasaFaltanteTexto: moneda.tasas_faltantes.length
          ? moneda.tasas_faltantes
            .map((falta) => `${falta.moneda_origen} → ${falta.moneda_destino} (${falta.fecha})`)
            .join(", ")
          : null,
      }));
    }

    const cuentasPat = patrimonioData.cuentas || [];
    if (modoComposicion === "cuenta") {
      return cuentasPat.map((c) => {
        const faltaTasa = c.saldo_convertido === null;
        return {
          id: c.id,
          etiqueta: c.nombre,
          subetiqueta: c.moneda_original,
          valor: faltaTasa ? null : c.saldo_convertido,
          moneda: monedaBase,
          tasaFaltanteTexto: faltaTasa
            ? `Falta tasa ${c.moneda_original} → ${monedaBase}`
            : null,
        };
      });
    }

    const porMoneda = new Map<string, { total: number; faltante: boolean }>();
    for (const c of cuentasPat) {
      const actual = porMoneda.get(c.moneda_original) || { total: 0, faltante: false };
      if (c.saldo_convertido === null) {
        actual.faltante = true;
      } else {
        actual.total += c.saldo_convertido;
      }
      porMoneda.set(c.moneda_original, actual);
    }

    return Array.from(porMoneda.entries()).map(([mon, info]) => ({
      id: mon,
      etiqueta: mon,
      valor: info.faltante ? null : Math.round(info.total * 100) / 100,
      moneda: monedaBase,
      tasaFaltanteTexto: info.faltante ? `Falta tasa ${mon} → ${monedaBase}` : null,
    }));
  }, [evolucion, patrimonioData, modoComposicion, monedaBase]);

  const puntos = evolucion?.puntos || [];

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "18px", marginTop: "20px" }}>
      {errorConsulta && <BannerAviso tipo="error" texto={errorConsulta} autoOcultarMs={0} />}

      {/* Gráfica 1: Composición del Patrimonio */}
      <Tarjeta style={{ display: "flex", flexDirection: "column", gap: "14px" }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: "10px" }}>
          <div>
            <h3 style={{ fontSize: "16px", fontWeight: 800, margin: 0 }}>Composición del Patrimonio ({monedaBase})</h3>
            <p style={{ fontSize: "12.5px", color: "var(--text-secondary)", margin: "2px 0 0" }}>
              Distribución valorada en tu moneda base por cuenta o por moneda.
            </p>
          </div>
          <div style={{ display: "flex", gap: "6px" }}>
            <Boton
              variante={modoComposicion === "cuenta" ? "primario" : "secundario"}
              tamano="sm"
              onClick={() => setModoComposicion("cuenta")}
            >
              Por Cuenta
            </Boton>
            <Boton
              variante={modoComposicion === "moneda" ? "primario" : "secundario"}
              tamano="sm"
              onClick={() => setModoComposicion("moneda")}
            >
              Por Moneda
            </Boton>
          </div>
        </div>

        <GraficaBarrasHorizontales
          items={itemsComposicion}
          monedaPorDefecto={monedaBase}
          vacioTexto="Aún no tienes cuentas con saldo para mostrar composición."
        />
      </Tarjeta>

      {/* Gráfica 2: Evolución Mensual del Patrimonio al Cierre de Cada Mes */}
      <Tarjeta style={{ display: "flex", flexDirection: "column", gap: "14px" }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-end", flexWrap: "wrap", gap: "12px" }}>
          <div>
            <h3 style={{ fontSize: "16px", fontWeight: 800, margin: 0 }}>
              Evolución Mensual del Patrimonio ({monedaBase})
            </h3>
            <p style={{ fontSize: "12.5px", color: "var(--text-secondary)", margin: "2px 0 0" }}>
              Valoración al cierre de cada mes con las tasas vigentes en esa fecha.
            </p>
          </div>

          <div style={{ display: "flex", gap: "8px", flexWrap: "wrap", alignItems: "flex-end" }}>
            <div className="form-group" style={{ margin: 0 }}>
              <label className="form-label" style={{ fontSize: "11px" }}>Desde</label>
              <input
                type="month"
                value={mesInicio}
                onChange={(e) => setMesInicio(e.target.value)}
                className="form-input"
                style={{ padding: "5px 8px", fontSize: "12.5px", width: "140px" }}
              />
            </div>
            <div className="form-group" style={{ margin: 0 }}>
              <label className="form-label" style={{ fontSize: "11px" }}>Hasta</label>
              <input
                type="month"
                value={mesFin}
                onChange={(e) => setMesFin(e.target.value)}
                className="form-input"
                style={{ padding: "5px 8px", fontSize: "12.5px", width: "140px" }}
              />
            </div>
            <div className="form-group" style={{ margin: 0 }}>
              <label className="form-label" style={{ fontSize: "11px" }}>Cuenta</label>
              <select
                value={cuentaFiltroId}
                onChange={(e) => setCuentaFiltroId(e.target.value)}
                className="form-select"
                style={{ padding: "5px 8px", fontSize: "12.5px", minWidth: "150px" }}
              >
                <option value="">Todas las cuentas</option>
                {cuentas.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.nombre} ({c.moneda})
                  </option>
                ))}
              </select>
            </div>
            <Boton
              variante="secundario"
              tamano="sm"
              onClick={() => setMostrarTabla((v) => !v)}
            >
              {mostrarTabla ? "Ocultar tabla" : "Ver tabla exacta"}
            </Boton>
          </div>
        </div>

        {cargando ? (
          <EstadoVacio
            mensaje="Calculando evolución del patrimonio..."
            submensaje="Estamos consultando los valores del período seleccionado."
          />
        ) : errorConsulta ? (
          <EstadoVacio
            mensaje="No se pudo mostrar la evolución."
            submensaje="Revisa el rango seleccionado o vuelve a intentarlo."
          />
        ) : puntos.length === 0 ? (
          <EstadoVacio
            mensaje="No hay datos de patrimonio para este período."
            submensaje="Prueba con otro rango de meses o selecciona otra cuenta."
          />
        ) : (
          <GraficaLineaEvolucion puntos={puntos} monedaBase={monedaBase} />
        )}

        {mostrarTabla && !cargando && puntos.length > 0 && (
          <div style={{ overflowX: "auto", marginTop: "6px" }}>
            <table style={{ width: "100%", borderCollapse: "collapse", fontSize: "12.5px" }}>
              <thead>
                <tr style={{ borderBottom: "1px solid var(--border-subtle)", textAlign: "left" }}>
                  <th style={{ padding: "6px 8px" }}>Mes</th>
                  <th style={{ padding: "6px 8px" }}>Fecha cierre</th>
                  <th style={{ padding: "6px 8px", textAlign: "right" }}>Patrimonio ({monedaBase})</th>
                </tr>
              </thead>
              <tbody>
                {puntos.map((p) => (
                  <tr key={p.mes} style={{ borderBottom: "1px solid var(--border-subtle)" }}>
                    <td style={{ padding: "6px 8px", fontWeight: 600 }}>{formatearMesCorto(p.mes)}</td>
                    <td style={{ padding: "6px 8px", color: "var(--text-secondary)" }}>{p.fecha_cierre}</td>
                    <td style={{ padding: "6px 8px", textAlign: "right", fontWeight: 700 }}>
                      {p.total !== null ? (
                        formatearMonto(p.total, monedaBase)
                      ) : (
                        <span style={{ color: "#B45309" }}>Falta tasa</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Tarjeta>
    </div>
  );
}
