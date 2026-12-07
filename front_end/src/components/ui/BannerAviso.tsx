"use client";

import React from "react";

export type TipoBanner = "exito" | "error" | "alerta" | "info";

const ESTILOS_BANNER: Record<TipoBanner, { bg: string; fg: string; border: string }> = {
  exito: { bg: "#ECFDF5", fg: "#065F46", border: "#A7F3D0" },
  error: { bg: "#FEF2F2", fg: "#991B1B", border: "#FCA5A5" },
  alerta: { bg: "#FFFBEB", fg: "#92400E", border: "#FDE68A" },
  info: { bg: "#EFF6FF", fg: "#1E40AF", border: "#BFDBFE" },
};

export interface BannerAvisoProps {
  tipo: TipoBanner;
  texto: React.ReactNode;
  accionTexto?: string;
  onAccion?: () => void;
  onCerrar?: () => void;
  style?: React.CSSProperties;
}

export default function BannerAviso({
  tipo,
  texto,
  accionTexto,
  onAccion,
  onCerrar,
  style,
}: BannerAvisoProps) {
  const c = ESTILOS_BANNER[tipo];
  return (
    <div
      style={{
        display: "flex",
        justifyContent: "space-between",
        alignItems: "center",
        gap: "12px",
        flexWrap: "wrap",
        padding: "11px 16px",
        borderRadius: "10px",
        fontSize: "13px",
        fontWeight: 600,
        backgroundColor: c.bg,
        color: c.fg,
        border: `1px solid ${c.border}`,
        ...style,
      }}
    >
      <span>{texto}</span>
      <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
        {accionTexto && onAccion && (
          <button
            type="button"
            className="btn btn-secondary"
            style={{ fontSize: "12px", padding: "4px 10px" }}
            onClick={onAccion}
          >
            {accionTexto}
          </button>
        )}
        {onCerrar && (
          <button
            type="button"
            onClick={onCerrar}
            style={{
              background: "none",
              border: "none",
              fontWeight: 700,
              cursor: "pointer",
              color: "inherit",
            }}
            title="Cerrar aviso"
          >
            ✕
          </button>
        )}
      </div>
    </div>
  );
}
