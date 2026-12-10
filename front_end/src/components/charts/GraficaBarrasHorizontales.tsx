"use client";

import { useState } from "react";
import { formatearMonto } from "../../utils/formato";

export interface ItemBarraHorizontal {
  id: string;
  etiqueta: string;
  subetiqueta?: string;
  valor: number | null;
  moneda: string;
  limite?: number | null;
  monedaLimite?: string | null;
  color?: string;
  tasaFaltanteTexto?: string | null;
}

interface GraficaBarrasHorizontalesProps {
  titulo?: string;
  items: ItemBarraHorizontal[];
  monedaPorDefecto: string;
  seleccionadoId?: string | null;
  onSeleccionar?: (id: string) => void;
  vacioTexto?: string;
}

export default function GraficaBarrasHorizontales({
  titulo,
  items,
  monedaPorDefecto,
  seleccionadoId,
  onSeleccionar,
  vacioTexto = "No hay datos para graficar en el rango seleccionado.",
}: GraficaBarrasHorizontalesProps) {
  const [hoverId, setHoverId] = useState<string | null>(null);

  if (items.length === 0) {
    return (
      <div style={{ padding: "24px 12px", textAlign: "center", fontSize: "13px", color: "var(--text-secondary)" }}>
        {vacioTexto}
      </div>
    );
  }

  const maxValor = Math.max(
    1,
    ...items.map((it) => Math.max(Math.abs(it.valor ?? 0), it.limite ?? 0))
  );

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "10px", width: "100%" }}>
      {titulo && (
        <div style={{ fontSize: "14px", fontWeight: 800, color: "var(--text-primary)" }}>
          {titulo}
        </div>
      )}

      <div style={{ display: "flex", flexDirection: "column", gap: "10px" }}>
        {items.map((it) => {
          const esActivo = seleccionadoId === it.id || hoverId === it.id;
          const esNegativo = (it.valor ?? 0) < 0;
          const porcentajeBarra =
            it.valor === null ? 0 : Math.min(100, (Math.abs(it.valor) / maxValor) * 100);
          const porcentajeLimite =
            it.limite && it.limite > 0 ? Math.min(100, (it.limite / maxValor) * 100) : null;
          const colorBarra =
            it.color || (esNegativo ? "#DC2626" : "var(--emerald-primary)");

          return (
            <div
              key={it.id}
              role={onSeleccionar ? "button" : undefined}
              tabIndex={onSeleccionar ? 0 : undefined}
              aria-label={
                it.tasaFaltanteTexto
                  ? `${it.etiqueta}: ${it.tasaFaltanteTexto}`
                  : `${it.etiqueta}: ${formatearMonto(
                      it.valor ?? 0,
                      it.moneda || monedaPorDefecto
                    )}`
              }
              onClick={() => onSeleccionar?.(it.id)}
              onKeyDown={(e) => {
                if (onSeleccionar && (e.key === "Enter" || e.key === " ")) {
                  e.preventDefault();
                  onSeleccionar(it.id);
                }
              }}
              onMouseEnter={() => setHoverId(it.id)}
              onMouseLeave={() => setHoverId(null)}
              onFocus={() => setHoverId(it.id)}
              onBlur={() => setHoverId(null)}
              style={{
                padding: "8px 10px",
                borderRadius: "10px",
                border:
                  seleccionadoId === it.id
                    ? "1.5px solid var(--emerald-primary)"
                    : "1px solid var(--border-subtle)",
                backgroundColor: esActivo ? "var(--surface-hover)" : "#FFFFFF",
                cursor: onSeleccionar ? "pointer" : "default",
                transition: "background-color 0.15s ease, border-color 0.15s ease",
              }}
            >
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "baseline",
                  gap: "8px",
                  flexWrap: "wrap",
                  marginBottom: "6px",
                }}
              >
                <div style={{ display: "flex", alignItems: "center", gap: "6px", minWidth: 0 }}>
                  <span style={{ fontSize: "13px", fontWeight: 700, color: "var(--text-primary)" }}>
                    {it.etiqueta}
                  </span>
                  {it.subetiqueta && (
                    <span style={{ fontSize: "11px", color: "var(--text-muted)" }}>
                      {it.subetiqueta}
                    </span>
                  )}
                </div>
                <div style={{ fontSize: "13px", fontWeight: 800, color: esNegativo ? "#DC2626" : "var(--text-primary)", whiteSpace: "nowrap" }}>
                  {it.tasaFaltanteTexto ? (
                    <span style={{ fontSize: "11.5px", color: "#B45309" }}>⚠ {it.tasaFaltanteTexto}</span>
                  ) : (
                    formatearMonto(it.valor ?? 0, it.moneda || monedaPorDefecto)
                  )}
                </div>
              </div>

              <div
                style={{
                  position: "relative",
                  width: "100%",
                  height: "12px",
                  borderRadius: "999px",
                  backgroundColor: "#E2E8F0",
                  overflow: "visible",
                }}
              >
                {it.valor !== null && (
                  <div
                    style={{
                      width: `${Math.max(porcentajeBarra, it.valor !== 0 ? 2 : 0)}%`,
                      height: "100%",
                      borderRadius: "999px",
                      backgroundColor: colorBarra,
                      transition: "width 0.25s ease",
                    }}
                  />
                )}
                {porcentajeLimite !== null && (
                  <div
                    title={`Límite de presupuesto: ${formatearMonto(it.limite!, it.monedaLimite || it.moneda || monedaPorDefecto)}`}
                    style={{
                      position: "absolute",
                      left: `${porcentajeLimite}%`,
                      top: "-3px",
                      bottom: "-3px",
                      width: "2.5px",
                      backgroundColor: "#0F172A",
                      borderRadius: "2px",
                    }}
                  />
                )}
              </div>

              {it.limite && it.limite > 0 && (
                <div style={{ marginTop: "4px", fontSize: "11px", color: "var(--text-muted)", display: "flex", justifyContent: "space-between", flexWrap: "wrap", gap: "6px" }}>
                  <span>
                    Límite: <strong>{formatearMonto(it.limite, it.monedaLimite || it.moneda || monedaPorDefecto)}</strong>
                  </span>
                  {onSeleccionar && (
                    <span style={{ color: "var(--emerald-primary)", fontWeight: 600 }}>
                      {seleccionadoId === it.id ? "Ocultar subcategorías ▲" : "Ver desglose ▼"}
                    </span>
                  )}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
