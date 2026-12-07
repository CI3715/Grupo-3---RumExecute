"use client";

import Tarjeta from "./Tarjeta";
import Boton from "./Boton";

export interface EstadoVacioProps {
  mensaje: string;
  submensaje?: string;
  accionTexto?: string;
  onAccion?: () => void;
}

export default function EstadoVacio({
  mensaje,
  submensaje,
  accionTexto,
  onAccion,
}: EstadoVacioProps) {
  return (
    <Tarjeta style={{ textAlign: "center", padding: "36px 20px" }}>
      <p style={{ fontSize: "14px", color: "var(--text-secondary)", marginBottom: submensaje || accionTexto ? "8px" : 0 }}>
        {mensaje}
      </p>
      {submensaje && (
        <p style={{ fontSize: "12.5px", color: "var(--text-muted)", marginBottom: accionTexto ? "14px" : 0 }}>
          {submensaje}
        </p>
      )}
      {accionTexto && onAccion && (
        <Boton variante="primario" onClick={onAccion}>
          {accionTexto}
        </Boton>
      )}
    </Tarjeta>
  );
}
