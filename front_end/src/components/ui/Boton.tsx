"use client";

import React from "react";

export type VarianteBoton = "primario" | "secundario" | "peligro" | "enlace";
export type TamanoBoton = "xs" | "sm" | "md";

export interface BotonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variante?: VarianteBoton;
  tamano?: TamanoBoton;
  sinSalto?: boolean;
}

const CLASE_POR_VARIANTE: Record<VarianteBoton, string> = {
  primario: "btn btn-primary",
  secundario: "btn btn-secondary",
  peligro: "btn btn-danger",
  enlace: "btn-link",
};

const ESTILO_POR_TAMANO: Record<TamanoBoton, React.CSSProperties> = {
  xs: { fontSize: "11.5px", padding: "3px 8px" },
  sm: { fontSize: "12.5px", padding: "5px 12px" },
  md: { fontSize: "13px", padding: "7px 14px" },
};

export default function Boton({
  variante = "secundario",
  tamano = "md",
  sinSalto = true,
  className = "",
  style,
  type = "button",
  children,
  ...rest
}: BotonProps) {
  const claseBase = CLASE_POR_VARIANTE[variante];
  const estiloTamano = variante === "enlace" ? undefined : ESTILO_POR_TAMANO[tamano];

  return (
    <button
      type={type}
      className={`${claseBase} ${className}`.trim()}
      style={{
        ...(estiloTamano || {}),
        ...(sinSalto ? { whiteSpace: "nowrap" } : {}),
        ...style,
      }}
      {...rest}
    >
      {children}
    </button>
  );
}
