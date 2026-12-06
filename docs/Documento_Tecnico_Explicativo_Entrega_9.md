# Documento técnico explicativo — Entrega 9

**Proyecto:** Cuentas Claras · **Equipo:** Grupo 3 — RumExecute
**Asignatura:** CI-3715 Ingeniería de Software · Universidad Simón Bolívar

## 1. Propósito y alcance

Este documento describe la arquitectura, las reglas de negocio, la persistencia local y la estrategia de pruebas de la Entrega 9 (*Presupuestos, Categorías e Informes*).

La entrega permite organizar el libro personal mediante categorías y subcategorías, definir presupuestos mensuales por categoría, consultar el avance en moneda base y mostrar el gasto agregado por categoría. También incorpora sugerencias locales al registrar movimientos y avisos no bloqueantes al alcanzar el umbral o superar el límite de un presupuesto (`RF-LIB-07`, `RF-PRE-01`, `RF-PRE-02`, `RF-PRE-03`, `RF-INF-02`, `RF-INF-06`).

Toda la funcionalidad se ejecuta en el dispositivo: no se agregan endpoints al servidor, no se envían conceptos de compras, categorías ni presupuestos al backend y la autenticación social permanece separada del libro personal (`RNF-02`, `RNF-03`, `INV-16`).

## 2. Requerimientos e invariantes cubiertos

| Área | Requerimientos y comportamiento |
|---|---|
| Jerarquía de categorías | Soporta categorías raíz y subcategorías de un segundo nivel. Una subcategoría hereda el tipo de su categoría padre y no se permiten hermanos duplicados ni tipos incompatibles (`RF-LIB-07`, `INV-04`). |
| Gestión de categorías | Permite crear, renombrar y archivar categorías. Eliminar requiere que la categoría y sus subcategorías no hayan tenido movimientos ni presupuestos; si están en uso, el sistema ofrece archivarlas. |
| Presupuestos mensuales | Define límites positivos en la moneda correspondiente, umbral configurable entre 1 % y 99 % y mes de vigencia desde `YYYY-MM`. El umbral predeterminado es 80 % (`RF-PRE-01`, `RF-PRE-03`, `INV-03`). |
| Vigencia y reemplazo mensual | Un presupuesto definido desde un mes afecta ese mes y los siguientes, sin alterar presupuestos o estados de meses anteriores. Quitarlo registra la eliminación desde el mes indicado. |
| Cálculo de avance | Suma gastos directos y de subcategorías, aplica ajustes efectivos y excluye ingresos y transferencias. Cada gasto se convierte a la moneda del presupuesto usando una tasa aplicable a su propia fecha (`RF-PRE-02`, `INV-02`, `INV-03`). |
| Estados del presupuesto | Clasifica el consumo como `EnOrden`, `CercaDelLimite` o `Excedido`. `Excedido` incluye el monto excedido conservando moneda y precisión decimal. |
| Avisos de cruce | Al registrar un gasto manual o una parte aplicada, informa una sola vez al cruzar el umbral y una sola vez al superar el límite. Los avisos nunca impiden guardar el movimiento (`RF-PRE-03`). |
| Informe por categoría | Consulta gastos en un rango de fechas, opcionalmente filtrados por cuenta, desglosados por raíz y subcategoría y expresados en moneda base. Incluye categorías archivadas que tuvieron gastos dentro del rango (`RF-INF-02`). |
| Sugerencias automáticas | Sugiere categorías mediante coincidencia exacta del concepto, coincidencia de palabras significativas, diccionario local y aprendizaje a partir de correcciones. Nunca asigna automáticamente ni propone categorías archivadas (`RF-INF-06`, `RNF-02`). |
| Privacidad y soberanía | Categorías, presupuestos, sugerencias e informes permanecen en SQLite local. Las operaciones no realizan peticiones HTTP ni usan servicios externos (`RNF-02`, `RNF-03`, `INV-16`). |

## 3. Arquitectura y responsabilidades

La implementación de la Entrega 9 reside en el cliente Tauri 2 y Next.js. Mantiene Arquitectura Hexagonal y Event Sourcing sobre SQLite.

### 3.1. Capa de Dominio (`front_end/src-tauri/src/dominio/`)

- **Categorías (`categoria.rs`):** Define `TipoCategoria`, categorías raíz y subcategorías, normalización de texto, jerarquía máxima de dos niveles, nombres normalizados y detección de categorías hermanas duplicadas.
- **Presupuestos (`presupuesto.rs`):** Define `PresupuestoMensual`, umbral por defecto de 80 %, validación de monto y umbral, vigencia mensual y estados exactos con `rust_decimal::Decimal`.
- **Monto (`monto.rs`):** Conserva cantidad y moneda como una unidad indivisible y evita operaciones entre monedas distintas.
- **Sugerencias (`sugerencia.rs`):** Implementa normalización, filtrado de palabras vacías y cortas, desempates deterministas y el índice para 50 000 movimientos.
- **Eventos (`evento.rs`):** Agrega las variantes inmutables `CategoriaCreada`, `CategoriaRenombrada`, `CategoriaArchivada`, `CategoriaEliminada`, `PresupuestoDefinido` y `PresupuestoEliminado`.

### 3.2. Capa de Aplicación (`front_end/src-tauri/src/aplicacion/`)

- **Casos de uso de categorías:** `crear_categoria.rs`, `listar_categorias.rs` y `gestionar_categorias.rs` proyectan el catálogo mediante replay de eventos y aplican las reglas de creación, renombre, archivo y eliminación.
- **Proyecciones:** `proyeccion_categorias.rs` reconstruye categorías vigentes, archivadas, relaciones padre-hijo y eventos históricos.
- **Presupuestos:** `presupuestos.rs` valida y persiste límites, proyecta el presupuesto aplicable a cada mes, suma gastos por rama categórica y calcula estados y tasas faltantes.
- **Informe:** `consultar_gasto_por_categoria.rs` filtra movimientos por rango y cuenta, valora gastos en moneda base y agrega resultados por categoría y subcategoría.
- **Sugerencias:** `sugerir_categoria.rs` construye un índice histórico en memoria y aplica la cascada determinista de sugerencia.
- **Registro de movimiento:** `registrar_movimiento.rs` valida categorías activas compatibles con el tipo de movimiento y devuelve avisos de presupuesto tras registrar un gasto.

### 3.3. Persistencia e IPC (`front_end/src-tauri/src/infraestructura/`, `comandos.rs`, `lib.rs`)

- Los nuevos eventos se almacenan con los demás eventos del libro en SQLite. No existe una tabla mutable independiente para categorías o presupuestos; el estado se obtiene por replay determinista.
- El serializador texto/JSON incluye todas las variantes de `EventoLibro`, por lo que categorías y presupuestos participan en exportación e importación.
- Los eventos E9 se fusionan por `id` con las garantías idempotentes ya establecidas para la Entrega 8.
- Tauri expone comandos para listar el árbol, crear subcategorías, renombrar, archivar, eliminar, definir o quitar presupuestos, consultar avances e informes y solicitar sugerencias.
- El servicio `front_end/src/services/presupuestosService.ts` ofrece una proyección equivalente en el entorno web y delega las operaciones persistentes al núcleo Tauri cuando está disponible.

### 3.4. Interfaz de Usuario (`front_end/src/components/`, `front_end/src/services/`)

- **Vista de presupuestos y categorías (`VistaPresupuestos.tsx`):** Presenta tres áreas: presupuestos mensuales, informe por categoría y administración del árbol.
- **Presupuestos:** Permite elegir categoría o subcategoría, límite, umbral y mes desde el cual aplica el presupuesto. Muestra gasto acumulado, porcentaje, barra de progreso y estado visual.
- **Informe:** Permite seleccionar rango de fechas y cuenta opcional; despliega categorías con subtotales y presupuestos asociados.
- **Categorías:** Permite crear raíces o subcategorías, renombrar, archivar y eliminar. Cuando una categoría tiene movimientos o presupuestos, muestra el motivo y ofrece archivarla.
- **Nuevo movimiento (`ModalNuevoMovimiento.tsx`):** Solicita una sugerencia mientras se escribe el concepto y permite aceptar o cambiarla antes de confirmar.
- **Avisos:** `page.tsx` recoge los avisos no bloqueantes producidos tras registrar un gasto y los muestra junto a la operación.

## 4. Reglas de cálculo

### 4.1. Cálculo efectivo de un gasto

Para cada gasto, la aplicación comienza con su monto registrado y resta o suma los ajustes que apuntan a ese movimiento. Un ajuste positivo reduce el gasto efectivo y un ajuste negativo lo aumenta, sin modificar el movimiento original.

### 4.2. Valoración multimoneda

El gasto se convierte a la moneda del presupuesto usando la tasa vigente para la fecha del gasto. No se aplica una tasa posterior ni se usa una conversión triangular sin datos. Si falta una tasa directa o inversa necesaria, el cálculo mantiene el estado como `tasa_faltante` y no muestra un porcentaje que pudiera interpretarse como válido.

### 4.3. Reglas de avance

Sea $G$ el gasto efectivo convertido a la moneda del presupuesto y $L$ el límite mensual:

- Si $G < L \cdot U/100$, el estado es `EnOrden`.
- Si $L \cdot U/100 \le G \le L$, el estado es `CercaDelLimite`.
- Si $G > L$, el estado es `Excedido` y el monto excedido es $G-L$.

Los cálculos usan `Decimal` en Rust y redondeo únicamente para presentación en la interfaz.

### 4.4. Casos de vigencia

Un presupuesto creado desde diciembre permanece proyectado en diciembre y meses posteriores. El mismo presupuesto no altera noviembre aunque el catálogo o el límite sean modificados en diciembre. La eliminación comienza desde el mes indicado y conserva los presupuestos históricos anteriores.

## 5. Persistencia y formato abierto

Los eventos creados por esta entrega tienen cargas útiles propias:

- `CategoriaCreada`: identificador, nombre, tipo y padre opcional.
- `CategoriaRenombrada`: identificador y nombre nuevo.
- `CategoriaArchivada`: identificador de la categoría o subcategoría.
- `CategoriaEliminada`: identificador eliminado.
- `PresupuestoDefinido`: categoría, monto límite con moneda, umbral y mes de inicio.
- `PresupuestoEliminado`: categoría y mes desde el cual termina la vigencia.

La especificación completa se mantiene en [`docs/formato-exportacion.md`](formato-exportacion.md). La fusión de eventos conserva idempotencia e inmutabilidad, por lo que importar o sincronizar varias veces no duplica categorías ni presupuestos.

## 6. Estrategia y ejecución de pruebas

### 6.1. Pruebas del núcleo Rust

El núcleo incluye pruebas de dominio y aplicación para:

- jerarquía de dos niveles y rechazo de un tercer nivel;
- herencia de tipo y nombres duplicados normalizados;
- renombre, archivo y eliminación condicionada al uso histórico;
- límites positivos y umbrales en el rango 1–99;
- estados exactos `EnOrden`, `CercaDelLimite` y `Excedido`;
- suma de subcategorías y aplicación de ajustes;
- valoración con tasas de la fecha del gasto y reporte de tasa faltante;
- cuadres de umbral y límite una sola vez;
- conservación de presupuestos entre meses;
- cascada determinista de sugerencias y exclusión de categorías archivadas;
- rendimiento de construcción y consulta del índice con 50 000 movimientos;
- persistencia SQLite y serialización/exportación de eventos E9;
- sincronización e idempotencia de categorías y presupuestos.

El resultado ejecutado con Rust estable fue:

```text
437 pruebas Rust aprobadas
0 pruebas Rust fallidas
```

### 6.2. Pruebas del frontend

Se creó `front_end/tests/entrega9_presupuestos.test.ts` para cubrir:

- normalización y extracción de palabras significativas;
- suma de subcategorías al presupuesto de la categoría padre;
- aviso único al cruzar umbral y límite;
- información de tasa faltante sin porcentaje inventado;
- informe filtrado por cuenta y desglose por subcategoría;
- sugerencia exacta, por palabras clave y por diccionario;
- ausencia de llamadas `fetch` o `XMLHttpRequest` en el servicio local.

El resultado ejecutado fue:

```text
21 pruebas TypeScript aprobadas
0 pruebas TypeScript fallidas
```

La comprobación estática TypeScript también terminó sin errores:

```text
pnpm run lint: exit code 0
```

Comandos utilizados:

```text
cd front_end
cargo test --manifest-path src-tauri/Cargo.toml
pnpm test
pnpm run lint
```

### 6.3. Estado de herramientas

La ejecución utilizó Node.js 20, pnpm 10 y Rust/Cargo estable 1.100.1. También se instalaron las dependencias nativas de Tauri requeridas por Linux, incluyendo GLib, GTK 3, WebKit2GTK 4.1 y AppIndicator.

## 7. Alcance restante identificado

- `obtener_detalle_cuenta.rs` contiene un marcador interno relacionado con eventos E9. Estas variantes no representan movimientos contables y no deben mostrarse como gasto o ingreso dentro del detalle de una cuenta.
- La categoría por defecto asociada a grupos está almacenada en `localStorage` y expuesta por el servicio local. Antes de la entrega final conviene verificar su integración Rust completa con `elegir_categoria_grupo` y el guardado en SQLite para evitar que esta preferencia dependa solo del navegador.
