"use client";

import React from "react";

export interface TarjetaProps extends React.HTMLAttributes<HTMLDivElement> {
  destacada?: boolean;
  compacta?: boolean;
}

export default function Tarjeta({
  destacada = false,
  compacta = false,
  style,
  children,
  ...rest
}: TarjetaProps) {
  return (
    <div
      style={{
        backgroundColor: "var(--surface-card)",
        border: destacada
          ? "2px solid var(--emerald-primary)"
          : "1px solid var(--border-subtle)",
        borderRadius: "14px",
        padding: compacta ? "14px 16px" : "20px",
        boxShadow: "0 1px 3px rgba(0,0,0,0.04)",
        ...style,
      }}
      {...rest}
    >
      {children}
    </div>
  );
}
