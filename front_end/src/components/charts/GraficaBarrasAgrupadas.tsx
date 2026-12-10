"use client";

import { useState } from "react";
import { PuntoEvolucionMensual, formatearMesCorto } from "../../services/informesService";
import { formatearMonto } from "../../utils/formato";

interface GraficaBarrasAgrupadasProps {
  puntos: PuntoEvolucionMensual[];
  monedaBase: string;
}

export default function GraficaBarrasAgrupadas({
  puntos,
  monedaBase,
}: GraficaBarrasAgrupadasProps) {
  const [activoIdx, setActivoIdx] = useState<number | null>(null);

  if (puntos.length === 0) {
    return (
      <div style={{ padding: "24px 12px", textAlign: "center", fontSize: "13px", color: "var(--text-secondary)" }}>
        No hay movimientos en el rango seleccionado.
      </div>
    );
  }

  const maxVal = Math.max(
    1,
    ...puntos.map((p) => Math.max(p.ingresos ?? 0, p.gastos ?? 0))
  );

  const W = Math.max(580, puntos.length * 64);
  const H = 240;
  const padL = 56;
  const padR = 20;
  const padT = 22;
  const padB = 42;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const pasoX = plotW / Math.max(1, puntos.length);
  const anchoBarra = Math.min(18, Math.max(8, pasoX * 0.28));
  const yDe = (v: number) => padT + plotH - (v / maxVal) * plotH;

  const puntoActivo = activoIdx !== null ? puntos[activoIdx] : null;
  const mesesFaltantes = puntos.filter((p) => p.tasas_faltantes.length > 0);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "10px", width: "100%" }}>
      {/* Leyenda y panel de valores exactos */}
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          flexWrap: "wrap",
          gap: "10px",
          padding: "8px 12px",
          borderRadius: "8px",
          backgroundColor: "var(--surface-hover)",
          border: "1px solid var(--border-subtle)",
          fontSize: "12.5px",
        }}
      >
        <div style={{ display: "flex", gap: "14px", alignItems: "center", flexWrap: "wrap" }}>
          <span style={{ display: "inline-flex", alignItems: "center", gap: "5px", fontWeight: 600 }}>
            <span style={{ width: "10px", height: "10px", borderRadius: "2px", backgroundColor: "#059669" }} />
            Ingresos
          </span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: "5px", fontWeight: 600 }}>
            <span style={{ width: "10px", height: "10px", borderRadius: "2px", backgroundColor: "#DC2626" }} />
            Gastos
          </span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: "5px", fontWeight: 600, color: "#B45309" }}>
            <span>⚠</span> Tasa faltante
          </span>
        </div>

        {puntoActivo ? (
          puntoActivo.tasas_faltantes.length === 0 ? (
            <div style={{ display: "flex", gap: "12px", flexWrap: "wrap", fontWeight: 600 }}>
              <span>{formatearMesCorto(puntoActivo.mes)}:</span>
              <span style={{ color: "#059669" }}>
                +{formatearMonto(puntoActivo.ingresos ?? 0, monedaBase)}
              </span>
              <span style={{ color: "#DC2626" }}>
                -{formatearMonto(puntoActivo.gastos ?? 0, monedaBase)}
              </span>
              <span style={{ color: (puntoActivo.neto ?? 0) >= 0 ? "#065F46" : "#991B1B" }}>
                Neto: {formatearMonto(puntoActivo.neto ?? 0, monedaBase)}
              </span>
            </div>
          ) : (
            <span style={{ color: "#B45309", fontWeight: 600 }}>
              ⚠ {formatearMesCorto(puntoActivo.mes)}: falta tasa{" "}
              {puntoActivo.tasas_faltantes
                .map((t) => `${t.moneda_origen} → ${t.moneda_destino} (${t.fecha})`)
                .join(", ")}
            </span>
          )
        ) : (
          <span style={{ color: "var(--text-muted)" }}>
            Toca o pasa el cursor por un mes para ver valores exactos.
          </span>
        )}
      </div>

      {/* Gráfica SVG */}
      <div style={{ width: "100%", overflowX: "auto" }}>
        <svg
          viewBox={`0 0 ${W} ${H}`}
          style={{ width: "100%", minWidth: `${Math.min(W, 460)}px`, height: "auto", display: "block" }}
          role="group"
          aria-label="Gráfica de evolución mensual de ingresos, gastos y resultado neto"
        >
          {[0, 0.25, 0.5, 0.75, 1].map((f) => {
            const val = maxVal * f;
            const y = yDe(val);
            return (
              <g key={f}>
                <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="#E2E8F0" strokeDasharray="3 3" />
                <text x={padL - 8} y={y + 4} textAnchor="end" fontSize="10" fill="#64748B">
                  {Math.round(val).toLocaleString("es-VE")}
                </text>
              </g>
            );
          })}

          {puntos.map((p, i) => {
            const centroX = padL + i * pasoX + pasoX / 2;
            const seleccionado = activoIdx === i;
            const sinTasa = p.tasas_faltantes.length > 0;
            const baseY = padT + plotH;
            const hIng = p.ingresos !== null ? Math.max(0, baseY - yDe(p.ingresos)) : 0;
            const hGas = p.gastos !== null ? Math.max(0, baseY - yDe(p.gastos)) : 0;

            return (
              <g
                key={p.mes}
                role="button"
                tabIndex={0}
                aria-label={
                  sinTasa
                    ? `${formatearMesCorto(p.mes)}: falta tasa de cambio`
                    : `${formatearMesCorto(p.mes)}: ingresos ${formatearMonto(p.ingresos ?? 0, monedaBase)}, gastos ${formatearMonto(p.gastos ?? 0, monedaBase)}, neto ${formatearMonto(p.neto ?? 0, monedaBase)}`
                }
                aria-pressed={seleccionado}
                style={{ cursor: "pointer" }}
                onMouseEnter={() => setActivoIdx(i)}
                onFocus={() => setActivoIdx(i)}
                onClick={() => setActivoIdx(i)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    setActivoIdx(i);
                  }
                }}
              >
                {seleccionado && (
                  <rect
                    x={padL + i * pasoX + 2}
                    y={padT}
                    width={Math.max(0, pasoX - 4)}
                    height={plotH}
                    rx="6"
                    fill="rgba(16, 185, 129, 0.08)"
                  />
                )}

                {sinTasa ? (
                  <g>
                    <line
                      x1={centroX}
                      y1={padT}
                      x2={centroX}
                      y2={baseY}
                      stroke="#F59E0B"
                      strokeDasharray="4 4"
                      strokeWidth="1.5"
                    />
                    <circle cx={centroX} cy={padT + 16} r="9" fill="#FEF3C7" stroke="#D97706" strokeWidth="1.5" />
                    <text x={centroX} y={padT + 20} textAnchor="middle" fontSize="11" fontWeight="800" fill="#B45309">
                      !
                    </text>
                  </g>
                ) : (
                  <>
                    <rect
                      x={centroX - anchoBarra - 2}
                      y={baseY - hIng}
                      width={anchoBarra}
                      height={hIng}
                      rx="3"
                      fill="#059669"
                    />
                    <rect
                      x={centroX + 2}
                      y={baseY - hGas}
                      width={anchoBarra}
                      height={hGas}
                      rx="3"
                      fill="#DC2626"
                    />
                  </>
                )}

                <text
                  x={centroX}
                  y={H - 16}
                  textAnchor="middle"
                  fontSize="10.5"
                  fontWeight={seleccionado ? "700" : "500"}
                  fill={sinTasa ? "#B45309" : "#475569"}
                >
                  {formatearMesCorto(p.mes)}
                </text>
              </g>
            );
          })}
        </svg>
      </div>

      {mesesFaltantes.length > 0 && (
        <div
          style={{
            padding: "10px 12px",
            borderRadius: "8px",
            backgroundColor: "#FFFBEB",
            border: "1px solid #FDE68A",
            fontSize: "12px",
            color: "#92400E",
          }}
        >
          <strong>Meses sin graficar por tasa faltante:</strong>{" "}
          {mesesFaltantes
            .map(
              (m) =>
                `${formatearMesCorto(m.mes)} (${m.tasas_faltantes
                  .map((t) => `${t.moneda_origen} → ${t.moneda_destino} (${t.fecha})`)
                  .join(", ")})`
            )
            .join(" · ")}
        </div>
      )}
    </div>
  );
}
