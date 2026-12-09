export const SIMBOLOS_MONEDA: Record<string, string> = {
  VES: "Bs.",
  USD: "$",
  EUR: "€",
  USDT: "USDT",
};

export const NOMBRES_MONEDA: Record<string, string> = {
  VES: "Bolívar",
  USD: "Dólar",
  EUR: "Euro",
  USDT: "Tether",
};

export const CATEGORIAS_GASTO: string[] = [
  "Alimentación",
  "Transporte",
  "Servicios",
  "Salud",
  "Educación",
  "Entretenimiento",
  "Otros gastos",
];

export const CATEGORIAS_INGRESO: string[] = [
  "Salario",
  "Ventas",
  "Regalos",
  "Otros ingresos",
];

export const ICONOS_CATEGORIAS: Record<string, string> = {
  Alimentación: "🛒",
  Transporte: "🚗",
  Servicios: "💡",
  Salud: "💊",
  Educación: "📚",
  Entretenimiento: "🎬",
  "Otros gastos": "📦",
  Salario: "💼",
  Ventas: "📈",
  Regalos: "🎁",
  "Otros ingresos": "💵",
};

export function formatearMonto(
  cantidad: string | number,
  moneda: string,
  decimales: number = 2
): string {
  const simbolo = SIMBOLOS_MONEDA[moneda] || moneda;
  const num = Number(String(cantidad ?? "0").trim().replace(",", "."));

  if (!Number.isFinite(num)) {
    return `${simbolo} 0,${"0".repeat(decimales)}`;
  }

  const [enteroRaw, decimal = ""] = Math.abs(num)
    .toFixed(decimales)
    .split(".");

  const entero = enteroRaw.replace(/\B(?=(\d{3})+(?!\d))/g, ".");

  const montoFormateado = decimales > 0 ? `${entero},${decimal}` : entero;

  return num < 0 ? `- ${simbolo} ${montoFormateado}` : `${simbolo} ${montoFormateado}`;
}

export function formatearMontoDecimal(
  cantidad: string,
  moneda: string,
  decimales: number = 2
): string {
  const simbolo = SIMBOLOS_MONEDA[moneda] || moneda;

  if (!Number.isInteger(decimales) || decimales < 0 || decimales > 8) {
    throw new Error("Cantidad de decimales inválida.");
  }

  const valor = cantidad.trim();

  if (!/^-?\d+(\.\d+)?$/.test(valor)) {
    throw new Error("Importe decimal inválido.");
  }

  const negativo = valor.startsWith("-");
  const absoluto = negativo ? valor.slice(1) : valor;

  const [enteroRaw, fraccion = ""] = absoluto.split(".");

  if (fraccion.length > decimales) {
    throw new Error("El importe excede la precisión de la moneda.");
  }

  const enteroNormalizado = enteroRaw.replace(/^0+(?=\d)/, "");

  const entero = enteroNormalizado.replace(
    /\B(?=(\d{3})+(?!\d))/g,
    "."
  );

  const decimal = fraccion.padEnd(decimales, "0");

  const montoFormateado = decimales > 0
    ? `${entero},${decimal}`
    : entero;

  const esCero =
    /^0+$/.test(enteroNormalizado) &&
    /^0*$/.test(fraccion);

  return negativo && !esCero
    ? `- ${simbolo} ${montoFormateado}`
    : `${simbolo} ${montoFormateado}`;
}

export function formatearMontoConSigno(
  cantidad: string | number,
  moneda: string,
  tipo: "gasto" | "ingreso" | "ajuste" | string
): string {
  const simbolo = SIMBOLOS_MONEDA[moneda] || moneda;
  const num = Number(String(cantidad ?? "0").trim().replace(",", "."));
  if (isNaN(num)) return `${simbolo} 0,00`;

  const [enteroRaw, decimal = "00"] = Math.abs(num).toFixed(2).split(".");
  const entero = enteroRaw.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const signo = tipo === "gasto" ? "-" : tipo === "ingreso" ? "+" : num >= 0 ? "+" : "-";
  return `${signo} ${simbolo} ${entero},${decimal}`;
}

export function normalizarMontoInput(valor: string, maxDecimales?: number): string {
  if (!valor) return "";
  let limpio = valor.replace(/[^0-9,\.]/g, "").replace(/\./g, ",");
  if (limpio.startsWith(",")) limpio = "0" + limpio;

  const partes = limpio.split(",");
  if (partes.length > 2) limpio = partes[0] + "," + partes.slice(1).join("");

  const [enteros, decimales] = limpio.split(",");
  const enterosNorm =
    enteros.length > 1 && enteros.startsWith("0") ? enteros.replace(/^0+/, "") || "0" : enteros;

  if (decimales === undefined) return enterosNorm;
  const decNorm = maxDecimales !== undefined ? decimales.slice(0, maxDecimales) : decimales;
  return `${enterosNorm},${decNorm}`;
}

export function completarDecimalesOnBlur(valor: string, decimalesPermitidos: number = 2): string {
  const normal = normalizarMontoInput(valor);
  if (decimalesPermitidos <= 0) {
    if (!normal || normal === "0" || normal === "0,") return "0";
    return normal;
  }
  const ceros = "0".repeat(decimalesPermitidos);
  if (!normal || normal === "0" || normal === "0,") return `0,${ceros}`;
  if (!normal.includes(",")) return `${normal},${ceros}`;

  const [enteros, decimales] = normal.split(",");
  const decFinal =
    decimales.length < decimalesPermitidos
      ? decimales.padEnd(decimalesPermitidos, "0")
      : decimales;
  return `${enteros || "0"},${decFinal}`;
}

export function calcularTotalesCuenta(
  saldoInicial: number,
  movs: Array<{ tipo: string; monto_num: number }> = []
) {
  let totalIngresos = 0;
  let totalGastos = 0;
  let totalAjustes = 0;

  for (const m of movs) {
    if (m.tipo === "ingreso") totalIngresos += m.monto_num;
    else if (m.tipo === "gasto") totalGastos += m.monto_num;
    else if (m.tipo === "ajuste") totalAjustes += m.monto_num;
  }

  return {
    totalIngresos,
    totalGastos,
    totalAjustes,
    saldoActual: saldoInicial + totalIngresos - totalGastos + totalAjustes,
  };
}
