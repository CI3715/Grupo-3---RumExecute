import test, { describe } from "node:test";
import assert from "node:assert";

if (typeof globalThis.window === "undefined") {
  const store = new Map<string, string>();
  const mockStorage = {
    getItem: (key: string) => store.get(key) ?? null,
    setItem: (key: string, val: string) => { store.set(key, val); },
    removeItem: (key: string) => { store.delete(key); },
    clear: () => { store.clear(); },
  };
  (globalThis as any).window = globalThis;
  (globalThis as any).localStorage = mockStorage;
}

import {
  calcularAvancesPresupuestosMes,
  evaluarAvisosCrucePresupuesto,
  consultarInformeGastoPorCategoria,
  extraerPalabrasSignificativas,
  normalizarTexto,
  sugerirCategoriaLocal,
  type CategoriaNodo,
} from "../src/services/presupuestosService";

const cuentas = [{ id: "cta-usd", nombre: "Caja USD", tipo: "efectivo", moneda: "USD", saldo_formateado: "$100,00" }];

const arbol: CategoriaNodo[] = [
  { id: "cat-alimentacion", nombre: "Alimentación", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "sub-mercado", nombre: "Mercado", tipo: "gasto", id_padre: "cat-alimentacion", archivada: false, de_fabrica: true },
  { id: "cat-salud", nombre: "Salud", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
  { id: "cat-otros-gastos", nombre: "Otros gastos", tipo: "gasto", id_padre: null, archivada: false, de_fabrica: true },
];

function gasto(id: string, monto: number, fecha: string, categoria: string, nota = "Compra") {
  return { id, id_cuenta: "cta-usd", tipo: "gasto" as const, monto_num: monto, monto_formateado: String(monto), fecha, categoria, nota, estado: "vigente" as const };
}

describe("Entrega 9: presupuestos, categorías, sugerencias e informes", () => {
  test("normaliza texto y extrae palabras significativas", () => {
    assert.equal(normalizarTexto("  ¡MERCADO del sábado!!!  "), "mercado del sabado");
    assert.deepEqual(extraerPalabrasSignificativas("Compra de mercado en el supermercado"), ["mercado", "supermercado"]);
  });

  test("las subcategorías forman parte del avance del presupuesto padre", () => {
    localStorage.setItem("cuentas_claras_e9_presupuestos_v1", JSON.stringify([{
      id: "pre-alim", id_categoria: "cat-alimentacion", monto_limite: 100,
      moneda_base: "USD", umbral_porcentaje: 80, mes_inicio: "2026-11",
    }]));

    const movimientosPorCuenta = {
      "cta-usd": [
        gasto("g1", 30, "2026-11-03", "cat-alimentacion", "Peaje"),
        gasto("g2", 50, "2026-11-06", "sub-mercado", "Mercado"),
      ],
    };

    const avances = calcularAvancesPresupuestosMes({
      mes: "2026-11", monedaBase: "USD", cuentas, movimientosPorCuenta,
      tasas: [], arbol,
    });

    assert.equal(avances.length, 1);
    assert.equal(avances[0].gastado, 80);
    assert.equal(avances[0].porcentaje_redondeado, 80);
    assert.equal(avances[0].estado, "cerca_del_limite");
  });

  test("cruza umbral y límite una sola vez por estado", () => {
    localStorage.setItem("cuentas_claras_e9_presupuestos_v1", JSON.stringify([{
      id: "pre-alim", id_categoria: "cat-alimentacion", monto_limite: 100,
      moneda_base: "USD", umbral_porcentaje: 80, mes_inicio: "2026-11",
    }]));
    localStorage.setItem("cuentas_claras_e9_avisos_cruce_v1", "{}");

    const avisoUmbral = evaluarAvisosCrucePresupuesto({
      mes: "2026-11", monedaBase: "USD", cuentas,
      movimientosPorCuenta: { "cta-usd": [gasto("g1", 85, "2026-11-10", "cat-alimentacion", "Mercado")] },
      tasas: [], arbol,
    });
    assert.equal(avisoUmbral.length, 1);
    assert.equal(avisoUmbral[0].estado, "cerca_del_limite");

    const repetido = evaluarAvisosCrucePresupuesto({
      mes: "2026-11", monedaBase: "USD", cuentas,
      movimientosPorCuenta: { "cta-usd": [gasto("g1", 90, "2026-11-10", "cat-alimentacion", "Mercado")] },
      tasas: [], arbol,
    });
    assert.equal(repetido.length, 0);

    const exceso = evaluarAvisosCrucePresupuesto({
      mes: "2026-11", monedaBase: "USD", cuentas,
      movimientosPorCuenta: { "cta-usd": [gasto("g1", 105, "2026-11-10", "cat-alimentacion", "Mercado")] },
      tasas: [], arbol,
    });
    assert.equal(exceso.length, 1);
    assert.equal(exceso[0].estado, "excedido");
    assert.equal(exceso[0].monto_excedido, 5);
  });

  test("informa tasa faltante y no inventa un porcentaje", () => {
    localStorage.setItem("cuentas_claras_e9_presupuestos_v1", JSON.stringify([{
      id: "pre-alim", id_categoria: "cat-alimentacion", monto_limite: 100,
      moneda_base: "USD", umbral_porcentaje: 80, mes_inicio: "2026-11",
    }]));

    const cuentasVES = [{ id: "cta-ves", nombre: "Caja VES", tipo: "efectivo", moneda: "VES", saldo_formateado: "Bs500" }];
    const movimientoVES = [{ id: "g-ves", id_cuenta: "cta-ves", tipo: "gasto" as const, monto_num: 500, monto_formateado: "500,00", fecha: "2026-11-05", categoria: "cat-alimentacion", nota: "Mercado", estado: "vigente" as const }];

    const avances = calcularAvancesPresupuestosMes({
      mes: "2026-11", monedaBase: "USD", cuentas: cuentasVES,
      movimientosPorCuenta: { "cta-ves": movimientoVES }, tasas: [], arbol,
    });

    assert.equal(avances[0].estado, "tasa_faltante");
    assert.equal(avances[0].gastado, null);
    assert.equal(avances[0].porcentaje_redondeado, null);
    assert.deepEqual(avances[0].tasa_faltante, { origen: "VES", destino: "USD", fecha: "2026-11-05" });
  });

  test("genera informe con subcategorías y filtro de cuenta", () => {
    localStorage.setItem("cuentas_claras_e9_presupuestos_v1", "[]");

    const informe = consultarInformeGastoPorCategoria({
      fechaDesde: "2026-11-01", fechaHasta: "2026-11-30", idCuentaFiltro: "cta-usd",
      monedaBase: "USD", cuentas, tasas: [], arbol,
      movimientosPorCuenta: { "cta-usd": [
        gasto("g1", 25, "2026-11-05", "sub-mercado", "Mercado"),
        gasto("g2", 10, "2026-11-10", "cat-alimentacion", "Almuerzo"),
        { id: "i1", id_cuenta: "cta-usd", tipo: "ingreso", monto_num: 100, monto_formateado: "100", fecha: "2026-11-01", categoria: "cat-alimentacion", estado: "vigente" },
      ] },
    });

    const alimentacion = informe.find((fila) => fila.id_categoria === "cat-alimentacion");
    if (!alimentacion) throw new Error("Falta la fila Alimentación en el informe");
    assert.equal(alimentacion.total, 35);
    if (!alimentacion.subcategorias[0]) throw new Error("Falta el desglose Mercado");
    assert.equal(alimentacion.subcategorias[0].total, 25);
  });

  test("sugerencias siguen la cascada determinista y pueden devolver vacío", async () => {
    const movimientosPorCuenta = {
      "cta-usd": [gasto("g1", 20, "2026-11-03", "sub-mercado", "Mercado del sábado")],
    };

    const exacta = await sugerirCategoriaLocal("MERCADO DEL SÁBADO", movimientosPorCuenta, arbol);
    assert.equal(exacta?.id_categoria, "sub-mercado");

    const farmacia = await sugerirCategoriaLocal("Compra en farmacia", movimientosPorCuenta, arbol);
    assert.equal(farmacia?.id_categoria, "cat-salud");

    const vacia = await sugerirCategoriaLocal("Regalo para Ana", movimientosPorCuenta, arbol);
    assert.equal(vacia, null);
  });

  test("los datos presupuestarios no se envían por funciones de red en el servicio local", async () => {
    const fs = await import("node:fs");
    const fuente = fs.readFileSync(new URL("../src/services/presupuestosService.ts", import.meta.url), "utf8");
    assert.doesNotMatch(fuente, /\bfetch\s*\(/);
    assert.doesNotMatch(fuente, /XMLHttpRequest/);
  });
});
