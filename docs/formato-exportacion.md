# Formato de exportacion del libro personal

La exportacion sin cifrar es texto UTF-8 con este encabezado de cuatro lineas,
seguido por un objeto JSON `EventoLibro` por linea:

```text
CUENTAS_CLARAS_LIBRO v1
FECHA_EXPORTACION: 2026-11-26T18:00:00Z
CANTIDAD_EVENTOS: 1
---
{"clase_evento":"CuentaCreada","id":"...","tipo":"cuenta_creada","momento_registro":"...","dispositivo_origen":"...","datos":{...}}
```

La cantidad del encabezado debe coincidir con los eventos serializados. Cada
evento conserva su identificador, tipo, instante, dispositivo de origen y datos
de dominio. El archivo completo se valida antes de fusionar eventos con el libro
local.

## Eventos de categorías y presupuestos

El formato conserva los eventos locales de la Entrega 9 mediante las mismas
reglas de exportación, cifrado, importación y sincronización de la Entrega 8.
Los eventos no contienen texto de red ni credenciales sociales.

### Categorías

- `CategoriaCreada`: crea una categoría o subcategoría. Los datos incluyen
  `id_categoria`, `nombre`, `tipo` (`gasto` o `ingreso`) y `id_padre` opcional.
  Una subcategoría hereda el tipo de su padre y solo puede existir como segundo
  nivel.
- `CategoriaRenombrada`: contiene `id_categoria` y `nombre_nuevo`. Los movimientos
  históricos conservan el identificador y muestran el nombre vigente proyectado.
- `CategoriaArchivada`: contiene `id_categoria`; conserva el historial y desactiva
  el uso nuevo de esa categoría o rama.
- `CategoriaEliminada`: contiene `id_categoria`; solo se utiliza cuando la categoría
  no tuvo movimientos ni presupuestos históricos.

### Presupuestos

- `PresupuestoDefinido`: define o reemplaza el límite desde `mes_inicio`. Los datos
  incluyen `id_categoria`, `monto_limite` con cantidad y moneda, `umbral_porcentaje`
  y `mes_inicio` normalizado al primer día del mes.
- `PresupuestoEliminado`: elimina la vigencia desde `mes_inicio`; los meses anteriores
  permanecen intactos. Los datos incluyen `id_categoria` y `mes_inicio`.

Ejemplo estructurado:

```json
{"clase_evento":"PresupuestoDefinido","id":"evt-presupuesto-1","tipo":"presupuesto_definido","momento_registro":"2026-12-04T12:00:00Z","dispositivo_origen":"disp-a","datos":{"id_categoria":"alimentacion","monto_limite":{"cantidad":"60000.00","moneda":"VES"},"umbral_porcentaje":80,"mes_inicio":"2026-12-01"}}
```

Los campos de moneda y cantidad utilizan las reglas decimales existentes del
libro. Al importar o sincronizar, los eventos se fusionan por identificador
como hechos idempotentes.

## Exportacion cifrada

El archivo cifrado es binario. Su encabezado tiene 68 bytes: el prefijo ASCII
`CC_CIFRADO_V1\n`, un byte de version, un byte de algoritmo, los parametros
Argon2id `m`, `t` y `p` como enteros little-endian de 32 bits, una sal aleatoria
de 16 bytes y un nonce XChaCha20 de 24 bytes. Le siguen el texto cifrado y la
etiqueta de autenticacion Poly1305.

Los parametros actuales de derivacion son 19 456 KiB de memoria, 2 iteraciones
y paralelismo 1; la clave derivada tiene 256 bits. El encabezado completo se
autentica como datos asociados. Una frase incorrecta o cualquier modificacion
del archivo impide descifrarlo. La frase de paso y las credenciales Git no se
incluyen en la exportacion.
