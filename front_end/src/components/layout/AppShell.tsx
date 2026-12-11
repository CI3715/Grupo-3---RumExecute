"use client";

import React, { useEffect, useState } from "react";
import { useAuth } from "../../context/AuthContext";
import { useLibro } from "../../context/LibroContext";
import Navbar from "./Navbar";
import AvisosFlotantes from "./AvisosFlotantes";
import BannerEstadoConexion from "./BannerEstadoConexion";
import { BannerAviso } from "../ui";
import ModalAuth from "../modals/ModalAuth";
import ModalAcercaDe from "../modals/ModalAcercaDe";

export default function AppShell({ children }: { children: React.ReactNode }) {
  const { usuario, avisoSesion, setAvisoSesion, cerrarSesion, estadoLibro } = useAuth();
  // Durante SSR y la primera renderización del cliente se utiliza el mismo valor.
  const [esTauri, setEsTauri] = useState(false);
  useEffect(() => {
    setEsTauri("__TAURI_INTERNALS__" in window);
  }, []);
  const esperandoLibro = esTauri && estadoLibro !== "listo";
  const {
    servidorOffline,
    sincronizandoGlobal,
    handleSincronizacionGlobal,
    avisoGlobal,
    setAvisoGlobal,
    avisosPresupuesto,
    descartarAvisoPresupuesto,
    modalAuth,
    modoAuth,
    abrirModalAuth,
    cerrarModalAuth,
    setVistaCuentas,
    setCuentaSeleccionadaId,
    setFiltroParHistorial,
    setModalAcercaDe,
    modalAcercaDe,
  } = useLibro();

  return (
    <div className="app-wrapper">
      <Navbar
        onNavigateHome={() => {
          setVistaCuentas("cuentas");
          setCuentaSeleccionadaId(null);
        }}
        usuario={usuario}
        onOpenAuth={abrirModalAuth}
        onCerrarSesion={cerrarSesion}
        servidorOffline={servidorOffline}
        onSincronizacionGlobal={handleSincronizacionGlobal}
        sincronizandoGlobal={sincronizandoGlobal}
        onOpenAcercaDe={() => setModalAcercaDe(true)}
      />

      <main className="app-main">
        {avisoGlobal && (
          <BannerAviso
            tipo={avisoGlobal.tipo}
            texto={avisoGlobal.texto}
            onCerrar={() => setAvisoGlobal(null)}
            style={{ marginBottom: "14px" }}
          />
        )}

        <AvisosFlotantes
          avisos={avisosPresupuesto}
          onDescartar={descartarAvisoPresupuesto}
        />

        <BannerEstadoConexion
          avisoSesion={avisoSesion}
          servidorOffline={servidorOffline}
          onAbrirLogin={() => {
            setAvisoSesion(null);
            abrirModalAuth("login");
          }}
          onCerrarAvisoSesion={() => setAvisoSesion(null)}
        />

        {esperandoLibro ? (
          <div role="status" style={{ padding: "2rem", textAlign: "center" }}>
            {estadoLibro === "error"
              ? "No se pudo preparar el libro activo. Reinicia la aplicación para recuperar la sesión."
              : "Preparando el libro de esta sesión…"}
          </div>
        ) : children}
      </main>

      <footer className="app-footer">
        <div style={{ display: "flex", alignItems: "center", gap: "8px", fontWeight: 500, flexWrap: "wrap" }}>
          <span>Datos personales en tu dispositivo</span>
          <span style={{ color: "var(--border-subtle)" }}>•</span>
          <span style={{ color: "var(--text-muted)" }}>Sincronización colaborativa opcional</span>
        </div>
      </footer>

      <ModalAuth
        isOpen={modalAuth}
        modoInicial={modoAuth}
        onClose={cerrarModalAuth}
        onLoginExitoso={() => {
          cerrarModalAuth();
          setVistaCuentas("cuentas");
          setCuentaSeleccionadaId(null);
          setFiltroParHistorial(null);
          setAvisoSesion(null);
        }}
      />
      <ModalAcercaDe
        isOpen={modalAcercaDe}
        onClose={() => setModalAcercaDe(false)}
      />
    </div>
  );
}
