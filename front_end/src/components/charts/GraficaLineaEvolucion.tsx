"use client";

import { useState } from "react";
import { PuntoEvolucionPatrimonio, formatearMesCorto } from "../../services/informesService";
import { formatearMonto } from "../../utils/formato";

interface GraficaLineaEvolucionProps {
  puntos: PuntoEvolucionPatrimonio[];
  monedaBase: string;
}

export default function GraficaLineaEvolucion({
  puntos,
  monedaBase,
}: GraficaLineaEvolucionProps) {
  const [activoIdx, setActivoIdx] = useState<number | null>(null);

  if (puntos.length === 0) {
    return (
      <div style={{ padding: "24px 12px", textAlign: "center", fontSize: "13px", color: "var(--text-secondary)" }}>
        No hay datos en el rango seleccionado para graficar la evolución del patrimonio.
      </div>
    );
  }

  const valoresValidos = puntos
    .map((p) => p.total)
    .filter((v): v is number => v !== null);

  const minVal = valoresValidos.length > 0 ? Math.min(0, ...valoresValidos) : 0;
  const maxVal = valoresValidos.length > 0 ? Math.max(1, ...valoresValidos) : 100;
  const rango = Math.max(1, maxVal - minVal);

  const W = Math.max(540, puntos.length * 56);
  const H = 220;
  const padL = 56;
  const padR = 24;
  const padT = 22;
  const padB = 36;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const xDe = (i: number) =>
    puntos.length === 1 ? padL + plotW / 2 : padL + (i / (puntos.length - 1)) * plotW;
  const yDe = (v: number) => padT + plotH - ((v - minVal) / rango) * plotH;

  // Segmentos contiguos sin unir puntos que tienen un mes con tasa faltante en medio
  const segmentos: string[] = [];
  let actual: string[] = [];
  puntos.forEach((p, i) => {
    if (p.total !== null) {
      actual.push(`${xDe(i).toFixed(1)},${yDe(p.total).toFixed(1)}`);
    } else if (actual.length > 0) {
      segmentos.push(actual.join(" "));
      actual = [];
    }
  });
  if (actual.length > 0) segmentos.push(actual.join(" "));

  const puntoActivo = activoIdx !== null ? puntos[activoIdx] : null;
  const mesesFaltantes = puntos.filter((p) => p.total === null && p.tasas_faltantes.length > 0);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "10px", width: "100%" }}>
      {/* Panel de valor exacto al tocar / pasar el cursor */}
      <div
        style={{
          minHeight: "34px",
          padding: "6px 12px",
          borderRadius: "8px",
          backgroundColor: "var(--surface-hover)",
          border: "1px solid var(--border-subtle)",
          fontSize: "12.5px",
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          flexWrap: "wrap",
          gap: "8px",
        }}
      >
        {puntoActivo ? (
          puntoActivo.total !== null ? (
            <>
              <span>
                Cierre <strong>{formatearMesCorto(puntoActivo.mes)}</strong> ({puntoActivo.fecha_cierre}):
              </span>
              <strong style={{ color: "var(--emerald-primary)", fontSize: "13.5px" }}>
                {formatearMonto(puntoActivo.total, monedaBase)}
              </strong>
            </>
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
            Pasa el cursor o toca cualquier mes para ver el valor exacto al cierre.
          </span>
        )}
      </div>

      {/* SVG responsive con scroll horizontal suave en pantallas pequeñas (360px+) */}
      <div style={{ width: "100%", overflowX: "auto" }}>
        <svg
          viewBox={`0 0 ${W} ${H}`}
          style={{ width: "100%", minWidth: `${Math.min(W, 420)}px`, height: "auto", display: "block" }}
          role="group"
          aria-label="Gráfica de evolución mensual del patrimonio"
        >
          {/* Líneas guía horizontales */}
          {[0, 0.25, 0.5, 0.75, 1].map((f) => {
            const val = minVal + rango * f;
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

          {/* Segmentos de línea */}
          {segmentos.map((pts, idx) => (
            <polyline
              key={idx}
              fill="none"
              stroke="#059669"
              strokeWidth="2.8"
              strokeLinecap="round"
              strokeLinejoin="round"
              points={pts}
            />
          ))}

          {/* Puntos válidos y marcadores de tasa faltante */}
          {puntos.map((p, i) => {
            const x = xDe(i);
            const seleccionado = activoIdx === i;

            return (
              <g
                key={p.mes}
                role="button"
                tabIndex={0}
                aria-label={
                  p.total !== null
                    ? `${formatearMesCorto(p.mes)}: ${formatearMonto(p.total, monedaBase)}`
                    : `${formatearMesCorto(p.mes)}: falta tasa de cambio`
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
                {p.total !== null ? (
                  <>
                    <circle
                      cx={x}
                      cy={yDe(p.total)}
                      r={seleccionado ? 6.5 : 4.5}
                      fill={seleccionado ? "#047857" : "#FFFFFF"}
                      stroke="#059669"
                      strokeWidth="2.5"
                    />
                  </>
                ) : (
                  <g>
                    <line
                      x1={x}
                      y1={padT}
                      x2={x}
                      y2={H - padB}
                      stroke="#F59E0B"
                      strokeDasharray="4 4"
                      strokeWidth="1.5"
                    />
                    <circle cx={x} cy={padT + 14} r="9" fill="#FEF3C7" stroke="#D97706" strokeWidth="1.5" />
                    <text x={x} y={padT + 18} textAnchor="middle" fontSize="11" fontWeight="800" fill="#B45309">
                      !
                    </text>
                  </g>
                )}

                <text
                  x={x}
                  y={H - 12}
                  textAnchor="middle"
                  fontSize="10.5"
                  fontWeight={seleccionado ? "700" : "500"}
                  fill={p.total === null ? "#B45309" : "#475569"}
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
                  .map((t) => `${t.moneda_origen} → ${t.moneda_destino} al ${t.fecha}`)
                  .join(", ")})`
            )
            .join(" · ")}
        </div>
      )}
    </div>
  );
}
