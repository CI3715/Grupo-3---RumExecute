"use client";

import { useLibro } from "../../context/LibroContext";
import VistaPresupuestos from "../../views/presupuestos/VistaPresupuestos";

export default function PaginaPresupuestos() {
  const {
    monedaBaseActual,
    cuentas,
    movimientosPorCuenta,
    tasasHistorial,
    categoriasGasto,
    categoriasIngreso,
    cargarCategoriasTauri,
  } = useLibro();

  return (
    <VistaPresupuestos
      monedaBase={monedaBaseActual}
      cuentas={cuentas}
      movimientosPorCuenta={movimientosPorCuenta}
      tasas={tasasHistorial}
      categoriasGasto={categoriasGasto}
      categoriasIngreso={categoriasIngreso}
      onCategoriasActualizadas={() => {
        cargarCategoriasTauri();
      }}
    />
  );
}
