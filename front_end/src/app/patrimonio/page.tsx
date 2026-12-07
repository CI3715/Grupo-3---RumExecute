"use client";

import { useRouter } from "next/navigation";
import { useLibro } from "../../context/LibroContext";
import VistaPatrimonio from "../../views/patrimonio/VistaPatrimonio";
import PanelGraficasPatrimonio from "../../views/patrimonio/PanelGraficasPatrimonio";

export default function PaginaPatrimonio() {
  const router = useRouter();
  const {
    patrimonioData,
    monedasDisponibles,
    monedaBaseActual,
    fechaConsultaPatrimonio,
    setFechaConsultaPatrimonio,
    handleCambiarMonedaBase,
    handleGuardarTasa,
    setFiltroParHistorial,
    cuentas,
    saldosIniciales,
    movimientosPorCuenta,
    tasasHistorial,
  } = useLibro();

  if (!patrimonioData) {
    return (
      <div style={{ padding: "40px", textAlign: "center", color: "var(--text-muted)" }}>
        Cargando valuación de patrimonio...
      </div>
    );
  }

  return (
    <>
      <VistaPatrimonio
        data={patrimonioData}
        monedasDisponibles={monedasDisponibles}
        monedaBaseActual={monedaBaseActual}
        fechaConsulta={fechaConsultaPatrimonio}
        onCambiarFecha={setFechaConsultaPatrimonio}
        onCambiarMonedaBase={handleCambiarMonedaBase}
        onGuardarTasa={handleGuardarTasa}
        onIrATasas={(origen, destino) => {
          if (origen && destino) setFiltroParHistorial({ origen, destino });
          router.push("/tasas");
        }}
        onOpenCrearMoneda={() => router.push("/tasas")}
      />

      <PanelGraficasPatrimonio
        patrimonioData={patrimonioData}
        monedaBase={monedaBaseActual}
        cuentas={cuentas}
        saldosIniciales={saldosIniciales}
        movimientosPorCuenta={movimientosPorCuenta}
        tasas={tasasHistorial}
      />
    </>
  );
}
