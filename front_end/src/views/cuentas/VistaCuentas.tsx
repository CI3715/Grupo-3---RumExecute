"use client";

import SubtotalesGrid, { SubtotalMoneda } from "./SubtotalesGrid";
import ListaCuentas, { CuentaItem } from "./ListaCuentas";
import DetalleCuenta, { DetalleCuentaData } from "./DetalleCuenta";
import { EntradaMovimientoForm } from "../../components/modals/ModalNuevoMovimiento";
import { EntradaCorreccionForm, MovimientoItem } from "../../components/modals/ModalCorregirMovimiento";
import { Boton } from "../../components/ui";

interface VistaCuentasProps {
  vista: "cuentas" | "detalle";
  cuentas: CuentaItem[];
  subtotales: SubtotalMoneda[];
  cuentaActivaDetalle: DetalleCuentaData | null;
  categoriasGasto: string[];
  categoriasIngreso: string[];
  movimientosPorCuenta: Record<string, MovimientoItem[]>;
  onAbrirNuevaCuenta: () => void;
  onSeleccionarCuenta: (id: string) => void;
  onVolverACuentas: () => void;
  onCrearCategoria: (entrada: { nombre: string; tipo: "gasto" | "ingreso" }) => Promise<boolean>;
  onRegistrarMovimiento: (entrada: EntradaMovimientoForm) => Promise<boolean>;
  onCorregirMovimiento: (entrada: EntradaCorreccionForm) => Promise<boolean>;
}

export default function VistaCuentas({
  vista,
  cuentas,
  subtotales,
  cuentaActivaDetalle,
  categoriasGasto,
  categoriasIngreso,
  movimientosPorCuenta,
  onAbrirNuevaCuenta,
  onSeleccionarCuenta,
  onVolverACuentas,
  onCrearCategoria,
  onRegistrarMovimiento,
  onCorregirMovimiento,
}: VistaCuentasProps) {
  if (vista === "detalle" && cuentaActivaDetalle) {
    return (
      <DetalleCuenta
        cuenta={cuentaActivaDetalle}
        categoriasGasto={categoriasGasto}
        categoriasIngreso={categoriasIngreso}
        movimientosPorCuenta={movimientosPorCuenta}
        onCrearCategoria={onCrearCategoria}
        onVolver={onVolverACuentas}
        onRegistrarMovimiento={onRegistrarMovimiento}
        onCorregirMovimiento={onCorregirMovimiento}
      />
    );
  }

  return (
    <>
      <div className="hero-section">
        <div>
          <h1 className="hero-title">Tu dinero, en orden.</h1>
          <p className="hero-subtitle">Todas tus cuentas en un solo lugar, sin mezclar monedas.</p>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: "12px", flexWrap: "wrap" }}>
          <div className="security-pill">
            <span>Solo en este dispositivo</span>
          </div>
          <Boton
            variante="primario"
            onClick={onAbrirNuevaCuenta}
            style={{ padding: "9px 18px", fontSize: "13px" }}
          >
            <span style={{ fontSize: "15px", fontWeight: 700 }}>+</span>
            <span>Nueva cuenta</span>
          </Boton>
        </div>
      </div>

      <SubtotalesGrid subtotales={subtotales} />

      <ListaCuentas
        cuentas={cuentas}
        onCrearPrimeraCuenta={onAbrirNuevaCuenta}
        onSeleccionarCuenta={onSeleccionarCuenta}
      />
    </>
  );
}
