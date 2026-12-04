"use client";

import React, { createContext, useContext, useState, useEffect, useCallback } from "react";
import {
  DatosUsuario,
  obtenerPerfil,
  cerrarSesion as cerrarSesionService,
  verificarEstadoServidor,
} from "../services/authService";

export interface UltimaExportacionSesion {
  ruta: string;
  eventos: number;
  cifrado: boolean;
  fecha: string;
}

interface AuthContextValue {
  usuario: DatosUsuario | null;
  setUsuario: React.Dispatch<React.SetStateAction<DatosUsuario | null>>;
  servidorOffline: boolean;
  setServidorOffline: React.Dispatch<React.SetStateAction<boolean>>;
  avisoSesion: string | null;
  setAvisoSesion: React.Dispatch<React.SetStateAction<string | null>>;
  ultimaExportacion: UltimaExportacionSesion | null;
  registrarUltimaExportacion: (info: UltimaExportacionSesion) => void;
  restaurandoSesion: boolean;
  cerrarSesion: () => Promise<void>;
}

const SESSION_KEY_ULTIMA_EXPORT = "cuentas_claras_ultima_exportacion_sesion";

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [usuario, setUsuario] = useState<DatosUsuario | null>(null);
  const [servidorOffline, setServidorOffline] = useState(false);
  const [avisoSesion, setAvisoSesion] = useState<string | null>(null);
  const [ultimaExportacion, setUltimaExportacion] = useState<UltimaExportacionSesion | null>(null);
  const [restaurandoSesion, setRestaurandoSesion] = useState(true);

  // Hidratar usuario cacheado y última exportación de la sesión actual
  useEffect(() => {
    //const cacheado = obtenerUsuarioCacheado();
    //if (cacheado) {
    //  setUsuario(cacheado);
    //}
    if (typeof window !== "undefined") {
      try {
        const raw = sessionStorage.getItem(SESSION_KEY_ULTIMA_EXPORT);
        if (raw) {
          setUltimaExportacion(JSON.parse(raw));
        }
      } catch {}
    }

    let cancelado = false;
    async function verificarInicial() {
      try {
        const activo = await verificarEstadoServidor();

        if (cancelado) return;
        setServidorOffline(!activo);

        const perfil = await obtenerPerfil();

        if (cancelado) return;
        setUsuario(perfil);
        setAvisoSesion(null);
      } catch (err: unknown) {
        if (cancelado) return;

        setUsuario(null);

        if (err instanceof Error && !err.message.includes("venció")) {
          setAvisoSesion("No se pudo restaurar la sesión. Comprueba la conexión e inténtalo nuevamente.");
        }
      } finally {
        if (!cancelado) {
          setRestaurandoSesion(false);
        }
      }
    }
    verificarInicial();
    return () => {
      cancelado = true;
    };
  }, []);

  const registrarUltimaExportacion = useCallback((info: UltimaExportacionSesion) => {
    setUltimaExportacion(info);
    if (typeof window !== "undefined") {
      try {
        sessionStorage.setItem(SESSION_KEY_ULTIMA_EXPORT, JSON.stringify(info));
      } catch {}
    }
  }, []);

  const cerrarSesion = useCallback(async () => {
    await cerrarSesionService();
    setUsuario(null);
    setAvisoSesion(null);
  }, []);

  return (
    <AuthContext.Provider
      value={{
        usuario,
        setUsuario,
        restaurandoSesion,
        servidorOffline,
        setServidorOffline,
        avisoSesion,
        setAvisoSesion,
        ultimaExportacion,
        registrarUltimaExportacion,
        cerrarSesion,
      }}
    >
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth(): AuthContextValue {
  const ctx = useContext(AuthContext);
  if (!ctx) {
    throw new Error("useAuth debe utilizarse dentro de AuthProvider.");
  }
  return ctx;
}
