"use client";

import { useLibro } from "../../context/LibroContext";
import VistaTasas from "../../views/tasas/VistaTasas";

export default function PaginaTasas() {
  const {
    tasasHistorial,
    monedasDisponibles,
    filtroParHistorial,
    handleGuardarTasa,
    handleEliminarTasa,
    handleCrearMoneda,
  } = useLibro();

  return (
    <VistaTasas
      tasas={tasasHistorial}
      monedas={monedasDisponibles}
      filtroPar={filtroParHistorial}
      onRegistrarTasa={handleGuardarTasa}
      onEliminarTasa={handleEliminarTasa}
      onCrearMoneda={handleCrearMoneda}
    />
  );
}
