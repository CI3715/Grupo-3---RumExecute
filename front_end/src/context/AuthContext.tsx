"use client";

import React, { createContext, useContext, useState, useEffect, useCallback } from "react";
import {
  DatosUsuario,
  EntradaLogin,
  iniciarSesion as iniciarSesionService,
  obtenerPerfil,
  cerrarSesion as cerrarSesionService,
  verificarEstadoServidor,
} from "../services/authService";
import { invoke } from "../services/tauriInvoke";
import { establecerContextoLibroActivo } from "../services/contextoLibroActivo";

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
  iniciarSesionConLibro: (entrada: EntradaLogin) => Promise<DatosUsuario>;
  contextoLibro: ContextoLibro | null;
  estadoLibro: EstadoLibro;
}

const SESSION_KEY_ULTIMA_EXPORT = "cuentas_claras_ultima_exportacion_sesion";
const SESSION_KEY_PERFIL_LIBRO = "cuentas_claras_perfil_libro_activo";
function publicarPerfilLibro(contexto: ContextoLibro | undefined) {
  establecerContextoLibroActivo(contexto ?? null);
  if (typeof window === "undefined") return;
  if (contexto === undefined) sessionStorage.removeItem(SESSION_KEY_PERFIL_LIBRO);
  else sessionStorage.setItem(SESSION_KEY_PERFIL_LIBRO, contexto.usuario_id ?? "anon");
}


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
    publicarPerfilLibro(undefined);
    async function verificarInicial() {
      setEstadoLibro("restaurando");

      const [activo, perfilRes] = await Promise.all([
        verificarEstadoServidor(),
        obtenerPerfil().then(
          (perfil) => ({ ok: true as const, perfil }),
          () => ({ ok: false as const, perfil: null })
        ),
      ]);
      if (cancelado) return;
      setServidorOffline(!activo && !perfilRes.ok);
      setUsuario(perfilRes.ok ? perfilRes.perfil : null);

      try {
        const contexto = await invoke<ContextoLibro>("obtener_contexto_libro");

        if (cancelado) return;

        publicarPerfilLibro(contexto);
        setContextoLibro(contexto);
        setEstadoLibro("listo");
      } catch (error) {
        if (cancelado) return;

        publicarPerfilLibro(undefined);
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

const iniciarSesionConLibro = useCallback(async (
  entrada: EntradaLogin
): Promise<DatosUsuario> => {
  const esTauri =
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in window;

  // Conservar el comportamiento de autenticación del navegador.
  if (!esTauri) {
    const sesion = await iniciarSesionService(entrada);
    setUsuario(sesion.usuario);
    return sesion.usuario;
  }

  let contextoAnterior = contextoLibro;
  if (!contextoAnterior || estadoLibro !== "listo") {
    try {
      contextoAnterior = await invoke<ContextoLibro>("obtener_contexto_libro");
    } catch {
      contextoAnterior = null;
    }
  }

  // No permitir nuevas operaciones durante el cambio de perfil.
  publicarPerfilLibro(undefined);
  setEstadoLibro("restaurando");
  setContextoLibro(null);

  let usuarioAutenticado: DatosUsuario;

  try {
    const sesion = await iniciarSesionService(entrada);
    usuarioAutenticado = sesion.usuario;
  } catch (error) {
    // Si la autenticación falló, recuperamos el contexto anterior si existía.
    if (contextoAnterior) {
      publicarPerfilLibro(contextoAnterior);
      setContextoLibro(contextoAnterior);
      setEstadoLibro("listo");
    } else {
      publicarPerfilLibro(undefined);
      setContextoLibro(null);
      setEstadoLibro("error");
    }
    throw error;
  }

  try {
    const contexto = await invoke<ContextoLibro>(
      "obtener_contexto_libro"
    );

    if (contexto.usuario_id !== usuarioAutenticado.id) {
      throw new Error(
        "El usuario autenticado no coincide con el libro activo."
      );
    }

    publicarPerfilLibro(contexto);
    setContextoLibro(contexto);
    setUsuario(usuarioAutenticado);
    setAvisoSesion(null);
    setEstadoLibro("listo");

    // La exportación anterior pertenece al perfil previo.
    setUltimaExportacion(null);
    sessionStorage.removeItem(SESSION_KEY_ULTIMA_EXPORT);

    return usuarioAutenticado;
  } catch (error) {
    // Rust podría haber cambiado el libro, por lo que
    // NO restauramos el contexto de la sesión anterior.
    publicarPerfilLibro(undefined);
    setContextoLibro(null);
    setEstadoLibro("error");
    setAvisoSesion(
      "Se inició sesión, pero no se pudo confirmar el libro activo."
    );
    throw error;
  }
}, [estadoLibro, contextoLibro]);

  const cerrarSesion = useCallback(async () => {
    // Impedir nuevas operaciones financieras mientras cambia el libro.
    publicarPerfilLibro(undefined);
    setEstadoLibro("restaurando");
    setContextoLibro(null);
  
    try {
      // Rust elimina la sesión y activa el libro invitado.
      await cerrarSesionService();
    
      // Obtener la generación del nuevo libro.
      const contexto = await invoke<ContextoLibro>(
        "obtener_contexto_libro"
      );
    
      publicarPerfilLibro(contexto);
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
        iniciarSesionConLibro,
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
