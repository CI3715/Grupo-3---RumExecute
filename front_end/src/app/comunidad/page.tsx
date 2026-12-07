"use client";

import { useAuth } from "../../context/AuthContext";
import { useLibro } from "../../context/LibroContext";
import VistaComunidad from "../../views/comunidad/VistaComunidad";

export default function PaginaComunidad() {
  const { usuario, setUsuario, setAvisoSesion } = useAuth();
  const {
    servidorOffline,
    cuentas,
    monedasDisponibles,
    abrirModalAuth,
  } = useLibro();

  return (
    <VistaComunidad
      key={usuario?.id || "anon"}
      usuario={usuario}
      monedas={monedasDisponibles}
      cuentasPersonales={cuentas}
      servidorOffline={servidorOffline}
      onSolicitarLogin={() => abrirModalAuth("login")}
      onSesionVencida={(msg) => {
        setUsuario(null);
        setAvisoSesion(msg || "Tu sesión venció, inicia sesión de nuevo");
      }}
    />
  );
}
