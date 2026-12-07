"use client";

import React from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "../../context/AuthContext";
import { useLibro } from "../../context/LibroContext";
import { verificarEstadoServidor } from "../../services/authService";
import { sincronizarCambios } from "../../services/syncService";
import Navbar from "./Navbar";
import AvisosFlotantes from "./AvisosFlotantes";
import BannerEstadoConexion from "./BannerEstadoConexion";
import { BannerAviso } from "../ui";
import ModalAuth from "../modals/ModalAuth";
import ModalAcercaDe from "../modals/ModalAcercaDe";

export default function AppShell({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const { usuario, setUsuario, avisoSesion, setAvisoSesion, cerrarSesion } = useAuth();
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
    cargarCuentasTauri,
    setModalAcercaDe,
    modalAcercaDe,
  } = useLibro();

  return (
    <div style={{ minHeight: "100vh", display: "flex", flexDirection: "column" }}>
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

      <main className="main-container">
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

        {children}
      </main>

      <footer className="app-footer">
        <div style={{ display: "flex", alignItems: "center", gap: "8px", fontWeight: 500 }}>
          <span>Datos guardados localmente</span>
          <span style={{ color: "var(--border-subtle)" }}>•</span>
          <span style={{ color: "var(--text-muted)" }}>Sin nube. Siempre tuyos.</span>
        </div>
      </footer>

      <ModalAuth
        isOpen={modalAuth}
        modoInicial={modoAuth}
        onClose={cerrarModalAuth}
        onLoginExitoso={(u) => {
          setUsuario(u);
          cerrarModalAuth();
          setVistaCuentas("cuentas");
          setCuentaSeleccionadaId(null);
          setFiltroParHistorial(null);
          setAvisoSesion(null);
          router.push("/");
          verificarEstadoServidor().then((activo) => {
            if (activo) {
              sincronizarCambios()
                .then(() => cargarCuentasTauri())
                .catch(() => {});
            }
          });
        }}
      />
      <ModalAcercaDe
        isOpen={modalAcercaDe}
        onClose={() => setModalAcercaDe(false)}
      />
    </div>
  );
}
