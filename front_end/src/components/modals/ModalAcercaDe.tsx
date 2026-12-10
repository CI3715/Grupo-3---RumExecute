"use client";

import { useEffect, useRef, useState } from "react";
import { obtenerVersionApp, InfoVersionApp } from "../../services/informesService";
import { Boton } from "../ui";

interface ModalAcercaDeProps {
  isOpen: boolean;
  onClose: () => void;
}

export default function ModalAcercaDe({ isOpen, onClose }: ModalAcercaDeProps) {
  const [info, setInfo] = useState<InfoVersionApp>({
    version: "1.0.0",
    nombre: "Cuentas Claras",
    licencia: "Apache-2.0",
  });
  const btnCerrarRef = useRef<HTMLButtonElement | null>(null);
  const elementoPrevioRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!isOpen) return;
    elementoPrevioRef.current = document.activeElement as HTMLElement | null;
    btnCerrarRef.current?.focus();

    obtenerVersionApp()
      .then((res) => setInfo(res))
      .catch(() => {});

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      elementoPrevioRef.current?.focus?.();
    };
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  return (
    <div
      className="modal-overlay"
      onMouseDown={(e) => e.target === e.currentTarget && onClose()}
    >
      <div
        className="modal-card"
        role="dialog"
        aria-modal="true"
        aria-labelledby="acerca-de-titulo"
        style={{ maxWidth: "460px" }}
      >
        <div className="modal-header">
          <div>
            <h3 id="acerca-de-titulo" className="modal-title">Acerca de {info.nombre}</h3>
            <p className="modal-subtitle">Versión v{info.version}</p>
          </div>
          <button ref={btnCerrarRef} onClick={onClose} className="btn-close" title="Cerrar" aria-label="Cerrar">
            ✕
          </button>
        </div>

        <div className="modal-body" style={{ display: "flex", flexDirection: "column", gap: "12px", fontSize: "13px" }}>
          <p style={{ margin: 0, color: "var(--text-secondary)", lineHeight: 1.5 }}>
            Billetera personal local-first, privada y multimoneda con soporte para gastos compartidos,
            presupuestos mensuales, informes gráficos offline y respaldos cifrados.
          </p>

          <div
            style={{
              padding: "12px 14px",
              borderRadius: "10px",
              backgroundColor: "var(--surface-hover)",
              border: "1px solid var(--border-subtle)",
              display: "flex",
              flexDirection: "column",
              gap: "6px",
            }}
          >
            <div style={{ display: "flex", justifyContent: "space-between" }}>
              <span style={{ color: "var(--text-muted)" }}>Versión instalada</span>
              <strong>v{info.version}</strong>
            </div>
            <div style={{ display: "flex", justifyContent: "space-between" }}>
              <span style={{ color: "var(--text-muted)" }}>Licencia</span>
              <strong>{info.licencia}</strong>
            </div>
            <div style={{ display: "flex", justifyContent: "space-between" }}>
              <span style={{ color: "var(--text-muted)" }}>Equipo</span>
              <strong>Grupo 3 — RumExecute</strong>
            </div>
          </div>

          <p style={{ margin: 0, fontSize: "12px", color: "var(--text-muted)", lineHeight: 1.45 }}>
            Tus datos financieros personales se guardan localmente en tu dispositivo. Consulta el archivo{" "}
            <code>THIRD-PARTY-NOTICES</code> incluido en la publicación para ver las licencias de componentes
            de terceros.
          </p>
        </div>

        <div className="modal-footer">
          <Boton variante="primario" onClick={onClose}>
            Cerrar
          </Boton>
        </div>
      </div>
    </div>
  );
}
