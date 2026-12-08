"use client";

import { useEffect, useState } from "react";
import { AvisoCrucePresupuesto } from "../../services/presupuestosService";
import { formatearMonto } from "../../utils/formato";

interface AvisosFlotantesProps {
  avisos: AvisoCrucePresupuesto[];
  onDescartar: (index: number) => void;
  /** Duración en ms antes de descartar automáticamente cada aviso flotante. */
  autoOcultarMs?: number;
}

export default function AvisosFlotantes({
  avisos,
  onDescartar,
  autoOcultarMs = 7000,
}: AvisosFlotantesProps) {
  const [pausado, setPausado] = useState(false);

  useEffect(() => {
    if (avisos.length === 0 || autoOcultarMs <= 0 || pausado) return;
    const timer = window.setTimeout(() => {
      onDescartar(avisos.length - 1);
    }, autoOcultarMs);
    return () => window.clearTimeout(timer);
  }, [avisos, autoOcultarMs, pausado, onDescartar]);

  if (avisos.length === 0) return null;

  return (
    <div
      onMouseEnter={() => setPausado(true)}
      onMouseLeave={() => setPausado(false)}
      style={{
        position: "fixed",
        top: "78px",
        right: "20px",
        zIndex: 90,
        width: "min(440px, calc(100vw - 32px))",
        display: "flex",
        flexDirection: "column",
        gap: "8px",
      }}
    >
      {avisos.map((av, idx) => (
        <div
          key={`${av.categoria_ruta}-${av.estado}-${idx}`}
          style={{
            display: "flex",
            alignItems: "flex-start",
            justifyContent: "space-between",
            gap: "12px",
            padding: "12px 16px",
            borderRadius: "12px",
            fontSize: "13px",
            fontWeight: 600,
            boxShadow: "0 10px 25px rgba(15, 23, 42, 0.14)",
            backgroundColor: av.estado === "excedido" ? "#FEF2F2" : "#FFFBEB",
            color: av.estado === "excedido" ? "#991B1B" : "#92400E",
            border: `1px solid ${av.estado === "excedido" ? "#FCA5A5" : "#FCD34D"}`,
          }}
        >
          <span>
            {av.estado === "excedido"
              ? `Presupuesto excedido en ${av.categoria_ruta}: llevas ${formatearMonto(av.gastado, av.moneda)} de ${formatearMonto(av.limite, av.moneda)} (excedido por ${formatearMonto(av.monto_excedido, av.moneda)}).`
              : `Cerca del límite en ${av.categoria_ruta}: alcanzaste el ${av.porcentaje}% (${formatearMonto(av.gastado, av.moneda)} de ${formatearMonto(av.limite, av.moneda)}).`}
          </span>
          <button
            type="button"
            onClick={() => onDescartar(idx)}
            style={{
              background: "none",
              border: "none",
              fontWeight: 700,
              cursor: "pointer",
              color: "inherit",
              flexShrink: 0,
            }}
            title="Cerrar aviso"
          >
            ✕
          </button>
        </div>
      ))}
    </div>
  );
}
