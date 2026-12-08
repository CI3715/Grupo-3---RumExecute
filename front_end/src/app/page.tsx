"use client";

import { useState } from "react";
import { useLibro } from "../context/LibroContext";
import VistaCuentas from "../views/cuentas/VistaCuentas";
import ModalNuevaCuenta from "../components/modals/ModalNuevaCuenta";

export default function PaginaMisCuentas() {
  const [modalNuevaCuenta, setModalNuevaCuenta] = useState(false);
  const {
    vistaCuentas,
    setVistaCuentas,
    cuentas,
    subtotales,
    cuentaActivaDetalle,
    categoriasGasto,
    categoriasIngreso,
    movimientosPorCuenta,
    errorValidacion,
    setErrorValidacion,
    abrirDetalleCuenta,
    setCuentaSeleccionadaId,
    cargarCuentasTauri,
    cargarCategoriasTauri,
    handleCrearCuenta,
    handleCrearCategoria,
    registrarMovimientoConSeguimiento,
    handleCorregirMovimiento,
  } = useLibro();

  return (
    <>
      <VistaCuentas
        vista={vistaCuentas}
        cuentas={cuentas}
        subtotales={subtotales}
        cuentaActivaDetalle={cuentaActivaDetalle}
        categoriasGasto={categoriasGasto}
        categoriasIngreso={categoriasIngreso}
        movimientosPorCuenta={movimientosPorCuenta}
        onAbrirNuevaCuenta={() => setModalNuevaCuenta(true)}
        onSeleccionarCuenta={abrirDetalleCuenta}
        onVolverACuentas={() => {
          setVistaCuentas("cuentas");
          setCuentaSeleccionadaId(null);
          cargarCuentasTauri();
          cargarCategoriasTauri();
        }}
        onCrearCategoria={handleCrearCategoria}
        onRegistrarMovimiento={registrarMovimientoConSeguimiento}
        onCorregirMovimiento={handleCorregirMovimiento}
      />

      <ModalNuevaCuenta
        isOpen={modalNuevaCuenta}
        onClose={() => {
          setModalNuevaCuenta(false);
          setErrorValidacion(null);
        }}
        onSubmit={async (e) => {
          const ok = await handleCrearCuenta(e);
          if (ok) setModalNuevaCuenta(false);
          return ok;
        }}
        errorExterno={errorValidacion}
      />
    </>
  );
}
