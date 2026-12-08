"use client";

interface BannerEstadoConexionProps {
  avisoSesion: string | null;
  servidorOffline: boolean;
  onAbrirLogin: () => void;
  onCerrarAvisoSesion: () => void;
}

export default function BannerEstadoConexion({
  avisoSesion,
  servidorOffline,
  onAbrirLogin,
  onCerrarAvisoSesion,
}: BannerEstadoConexionProps) {
  if (!avisoSesion && !servidorOffline) return null;

  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        padding: "10px 16px",
        marginBottom: "18px",
        borderRadius: "10px",
        fontSize: "13px",
        fontWeight: 500,
        backgroundColor: avisoSesion ? "#FEF2F2" : "#FFFBEB",
        color: avisoSesion ? "#B91C1C" : "#92400E",
        border: `1px solid ${avisoSesion ? "#FCA5A5" : "#FDE68A"}`,
      }}
    >
      <span>
        {avisoSesion || "Sin conexión con el servidor. Tu libro personal sigue funcionando normalmente."}
      </span>
      {avisoSesion && (
        <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
          {avisoSesion.includes("venció") && (
            <button
              type="button"
              onClick={onAbrirLogin}
              style={{
                background: "none",
                border: "none",
                color: "#B91C1C",
                fontWeight: 700,
                cursor: "pointer",
                textDecoration: "underline",
              }}
            >
              Iniciar sesión
            </button>
          )}
          <button
            type="button"
            onClick={onCerrarAvisoSesion}
            style={{
              background: "none",
              border: "none",
              color: "#B91C1C",
              fontWeight: 700,
              cursor: "pointer",
            }}
            title="Cerrar aviso"
          >
            ✕
          </button>
        </div>
      )}
    </div>
  );
}
