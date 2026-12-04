"use client";

import React, { createContext, useContext, useState, useEffect, useCallback } from "react";
import {
  DatosUsuario,
  obtenerPerfil,
  cerrarSesion as cerrarSesionService,
  verificarEstadoServidor,
} from "../services/authService";
import { invoke } from "@tauri-apps/api/core";

export interface UltimaExportacionSesion {
  ruta: string;
  eventos: number;
  cifrado: boolean;
  fecha: string;
}
export interface ContextoLibro {
  generacion: number;
  usuario_id: string | null;
}

type EstadoLibro = "restaurando" | "listo" | "error";

interface AuthContextValue {
  usuario: DatosUsuario | null;
  setUsuario: React.Dispatch<React.SetStateAction<DatosUsuario | null>>;
  servidorOffline: boolean;
  setServidorOffline: React.Dispatch<React.SetStateAction<boolean>>;
  avisoSesion: string | null;
  setAvisoSesion: React.Dispatch<React.SetStateAction<string | null>>;
  ultimaExportacion: UltimaExportacionSesion | null;
  registrarUltimaExportacion: (info: UltimaExportacionSesion) => void;
  cerrarSesion: () => Promise<void>;
  contextoLibro: ContextoLibro | null;
  estadoLibro: EstadoLibro;
}

const SESSION_KEY_ULTIMA_EXPORT = "cuentas_claras_ultima_exportacion_sesion";

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [usuario, setUsuario] = useState<DatosUsuario | null>(null);
  const [servidorOffline, setServidorOffline] = useState(false);
  const [avisoSesion, setAvisoSesion] = useState<string | null>(null);
  const [ultimaExportacion, setUltimaExportacion] = useState<UltimaExportacionSesion | null>(null);
  const [contextoLibro, setContextoLibro] = useState<ContextoLibro | null>(null);
  const [estadoLibro, setEstadoLibro] = useState<EstadoLibro>("restaurando");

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
      setEstadoLibro("restaurando");

      const activo = await verificarEstadoServidor();
      if (cancelado) return;
      setServidorOffline(!activo);

      try {
        // Puede restaurar el libro personal en Rust
        const perfil = await obtenerPerfil();

        if (cancelado) return;
        setUsuario(perfil);
      } catch (error) {
        if (cancelado) return;

        setUsuario(null);
      }

      try {
        const contexto = await invoke<ContextoLibro>("obtener_contexto_libro");

        if (cancelado) return;

        setContextoLibro(contexto);
        setEstadoLibro("listo");
      } catch (error) {
        if (cancelado) return;

        setContextoLibro(null);
        setEstadoLibro("error");
        setAvisoSesion("No se pudo preparar el libro. Comprueba la conexión e inténtalo nuevamente.");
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
    // Impedir nuevas operaciones financieras mientras cambia el libro.
    setEstadoLibro("restaurando");
    setContextoLibro(null);
  
    try {
      // Rust elimina la sesión y activa el libro invitado.
      await cerrarSesionService();
    
      // Obtener la generación del nuevo libro.
      const contexto = await invoke<ContextoLibro>(
        "obtener_contexto_libro"
      );
    
      setUsuario(null);
      setContextoLibro(contexto);
      setAvisoSesion(null);
      setEstadoLibro("listo");
    
      // La última exportación pertenece a la sesión anterior.
      setUltimaExportacion(null);
      sessionStorage.removeItem(SESSION_KEY_ULTIMA_EXPORT);
    } catch (error) {
      setEstadoLibro("error");
      setAvisoSesion(
        "No se pudo completar el cambio de sesión. Comprueba el estado de la aplicación."
      );
    
      throw error;
    }
  }, []);

  return (
    <AuthContext.Provider
      value={{
        usuario,
        setUsuario,
        servidorOffline,
        setServidorOffline,
        avisoSesion,
        setAvisoSesion,
        ultimaExportacion,
        registrarUltimaExportacion,
        cerrarSesion,
        contextoLibro,
        estadoLibro,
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
