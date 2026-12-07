"use client";

import React from "react";

export type TonoInsignia = "exito" | "alerta" | "peligro" | "neutro" | "info";

const COLORES_TONO: Record<TonoInsignia, { bg: string; fg: string }> = {
  exito: { bg: "#ECFDF5", fg: "#065F46" },
  alerta: { bg: "#FFFBEB", fg: "#B45309" },
  peligro: { bg: "#FEF2F2", fg: "#B91C1C" },
  neutro: { bg: "#F1F5F9", fg: "#475569" },
  info: { bg: "#EFF6FF", fg: "#1D4ED8" },
};

export interface InsigniaEstadoProps {
  tono?: TonoInsignia;
  children: React.ReactNode;
  style?: React.CSSProperties;
}

export default function InsigniaEstado({
  tono = "neutro",
  children,
  style,
}: InsigniaEstadoProps) {
  const { bg, fg } = COLORES_TONO[tono];
  return (
    <span
      style={{
        display: "inline-flex",
        alignItems: "center",
        fontSize: "11px",
        fontWeight: 700,
        padding: "3px 9px",
        borderRadius: "10px",
        backgroundColor: bg,
        color: fg,
        whiteSpace: "nowrap",
        ...style,
      }}
    >
      {children}
    </span>
  );
}
