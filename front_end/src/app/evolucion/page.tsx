"use client";

import { useLibro } from "../../context/LibroContext";
import VistaEvolucionMensual from "../../views/informes/VistaEvolucionMensual";

export default function PaginaEvolucionMensual() {
  const { monedaBaseActual, cuentas, movimientosPorCuenta, tasasHistorial } = useLibro();

  return (
    <VistaEvolucionMensual
      monedaBase={monedaBaseActual}
      cuentas={cuentas}
      movimientosPorCuenta={movimientosPorCuenta}
      tasas={tasasHistorial}
    />
  );
}
