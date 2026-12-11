# Cuentas Claras — Manual de instalación

**Versión:** 1.0.1  
**Equipo:** Grupo 3 — RumExecute  
**Asignatura:** CI-3715, Ingeniería de Software — Universidad Simón Bolívar  
**Plataformas:** Windows, Linux (Debian/Ubuntu) y Android

> Este manual está dirigido a quienes desean **instalar y utilizar la aplicación**, no a quienes desean compilarla desde el código fuente. Para usar las funciones financieras locales no es necesario instalar Rust, Node.js, Python, Docker ni PostgreSQL.

## 1. Descargar la versión oficial

Los instaladores se publican en el repositorio oficial:

- **Repositorio:** https://github.com/CI3715/Grupo-3---RumExecute
- **Release v1.0.1:** https://github.com/CI3715/Grupo-3---RumExecute/releases/tag/v1.0.1

En el apartado **Assets** del Release, descarga el archivo correspondiente a tu dispositivo:

| Sistema | Arquitectura | Archivo |
|---|---|---|
| Windows | 64 bits (x64) | [`cuentas_claras_1.0.1_x64_en-US.msi`](https://github.com/CI3715/Grupo-3---RumExecute/releases/download/v1.0.1/cuentas_claras_1.0.1_x64_en-US.msi) |
| Debian / Ubuntu | 64 bits (amd64 / x86_64) | [`cuentas_claras_1.0.1_amd64.deb`](https://github.com/CI3715/Grupo-3---RumExecute/releases/download/v1.0.1/cuentas_claras_1.0.1_amd64.deb) |
| Android | APK universal | [`app-universal-release.apk`](https://github.com/CI3715/Grupo-3---RumExecute/releases/download/v1.0.1/app-universal-release.apk) |

En el mismo Release están disponibles `SHA256SUMS.txt` para verificar los instaladores, `LICENSE` y `THIRD-PARTY-NOTICES`.

**Importante:** descarga los instaladores únicamente desde el Release oficial. No es necesario descargar el código fuente ni utilizar Git para instalar la aplicación.

## 2. Instalación en Windows

### Requisitos

- Equipo con Windows de **64 bits**.
- Permisos para ejecutar un instalador `.msi`.
- El componente **Microsoft Edge WebView2 Runtime** debe estar disponible. Normalmente está incluido en las versiones modernas de Windows; si falta, se puede obtener desde Microsoft.

### Pasos

1. Descarga `cuentas_claras_1.0.1_x64_en-US.msi` desde el Release.
2. Abre el archivo descargado con doble clic.
3. Sigue las instrucciones del asistente de instalación.
4. Cuando termine, abre **Cuentas Claras** desde el menú Inicio o el acceso directo creado por el instalador, si está disponible.
5. Comprueba que se abre la ventana principal y que puedes acceder a **Mis Cuentas**.

### Avisos de seguridad de Windows

Esta versión no dispone de un certificado comercial de firma de código para Windows. Por ello, **Windows Defender SmartScreen** puede mostrar una advertencia al abrir el instalador. Primero verifica que el archivo procede del Release oficial y, preferiblemente, comprueba su suma SHA-256 (sección 5). Si confías en el archivo, utiliza la opción que Windows ofrezca para continuar (por ejemplo, **Más información → Ejecutar de todas formas**). No ignores una advertencia si el origen o la integridad del archivo no se pueden verificar.

Si la aplicación no abre y Windows indica que falta WebView2, instala el runtime oficial de Microsoft e inténtalo de nuevo.

## 3. Instalación en Linux (Debian/Ubuntu)

### Requisitos

- Distribución Debian/Ubuntu compatible con paquetes `.deb`.
- Arquitectura **amd64 (x86_64)**.
- Entorno de escritorio compatible con las bibliotecas WebKitGTK utilizadas por Tauri.
- Permisos para instalar paquetes del sistema.

Puedes comprobar la arquitectura ejecutando:

```bash
dpkg --print-architecture
```

Debe mostrar `amd64` para utilizar el instalador publicado.

### Instalación desde la terminal (recomendada)

1. Descarga `cuentas_claras_1.0.1_amd64.deb` desde el Release.
2. Abre una terminal en la carpeta donde descargaste el archivo; normalmente, `Descargas`.
3. Ejecuta:

```bash
sudo apt install ./cuentas_claras_1.0.1_amd64.deb
```

4. Confirma la instalación cuando el gestor de paquetes lo solicite.
5. Busca **Cuentas Claras** en el menú de aplicaciones de tu escritorio y ábrela.

`apt` intentará instalar las dependencias disponibles en los repositorios de tu distribución. Si informa que no puede resolver alguna dependencia de WebKitGTK, comprueba que los repositorios están actualizados y que tu versión de Debian/Ubuntu dispone de los paquetes requeridos. No fuerces la instalación omitiendo dependencias.

### Instalación gráfica (alternativa)

También puedes abrir el `.deb` con el instalador de paquetes de tu distribución y seguir sus instrucciones. El nombre del programa para abrir paquetes puede variar según el escritorio.

### Desinstalación

Si necesitas desinstalar el programa, puedes hacerlo desde el gestor de paquetes. **Antes de desinstalar, exporta una copia de seguridad de cada libro que necesites conservar**, especialmente si planeas reinstalar o cambiar de equipo. No borres manualmente la carpeta de datos.

## 4. Instalación en Android

### Requisitos

- Teléfono o emulador con una versión reciente y compatible de Android.
- Espacio libre suficiente para instalar el APK.
- Permiso del sistema para instalar aplicaciones desde el navegador o gestor de archivos que utilices.

### Pasos

1. Desde el teléfono, entra al [Release v1.0.1](https://github.com/CI3715/Grupo-3---RumExecute/releases/tag/v1.0.1).
2. Descarga `app-universal-release.apk`.
3. Abre el archivo desde **Descargas** o tu gestor de archivos.
4. Si Android bloquea la instalación, concede temporalmente el permiso **Instalar aplicaciones desconocidas** a la aplicación desde la que abriste el APK. La ruta exacta depende del fabricante y de la versión de Android.
5. Confirma la instalación y, cuando termine, abre **Cuentas Claras** desde el menú de aplicaciones.
6. Una vez instalado, puedes retirar el permiso temporal para instalar aplicaciones desconocidas.

**Advertencia:** instala únicamente el APK del Release oficial. Si Android muestra que el paquete no se puede instalar, comprueba la compatibilidad del dispositivo, el espacio disponible y si existe otra instalación de la misma aplicación con una firma diferente.

**No desinstales la versión anterior para actualizar sin hacer antes una copia de seguridad**: Android puede eliminar los datos privados de la aplicación durante una desinstalación.

## 5. Verificación de integridad (SHA-256)

El Release incluye el archivo [`SHA256SUMS.txt`](https://github.com/CI3715/Grupo-3---RumExecute/releases/download/v1.0.1/SHA256SUMS.txt) con las huellas SHA-256 de los tres instaladores. Verificarlas permite detectar descargas incompletas o alteradas.

### En Linux

Guarda `SHA256SUMS.txt` junto al instalador descargado. Desde esa carpeta, ejecuta:

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

El resultado debe indicar `OK` para el instalador que tengas descargado. La opción `--ignore-missing` evita que se consideren errores los otros dos instaladores que no descargaste.

### En Windows (PowerShell)

Guarda `SHA256SUMS.txt` junto al `.msi` y ejecuta en esa carpeta:

```powershell
Get-FileHash .\cuentas_claras_1.0.1_x64_en-US.msi -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Compara el valor `Hash` calculado con el que aparece en la línea del instalador `.msi` dentro de `SHA256SUMS.txt`. Deben coincidir exactamente, sin importar mayúsculas o minúsculas.

Si las huellas **no coinciden**, elimina el archivo descargado y vuelve a obtenerlo del Release oficial. No continúes con la instalación.

## 6. Primer inicio y funcionamiento

1. Abre Cuentas Claras después de instalarla.
2. Puedes utilizar las funciones **personales sin iniciar sesión**: crear cuentas, registrar movimientos, administrar monedas y tasas, consultar patrimonio e informes y gestionar presupuestos.
3. Si quieres utilizar **amistades, grupos y gastos compartidos**, regístrate o inicia sesión. Estas funciones necesitan acceso al servidor colaborativo.
4. La aplicación publicada está configurada para conectarse al servidor de producción mediante HTTPS:

   https://grupo-3-rumexecute.onrender.com

5. Si no tienes conexión a Internet, las operaciones financieras personales y los informes locales siguen disponibles. Las funciones colaborativas pueden requerir conexión o sincronización posterior.

**Libros por usuario:** Cuentas Claras utiliza una base de datos local independiente para cada perfil autenticado. Al iniciar sesión por primera vez, el libro de invitado que exista puede trasladarse al primer usuario según la política de migración implementada. Al cerrar sesión se vuelve al libro local del perfil invitado; no se deben interpretar como un único libro los datos de usuarios diferentes.

**Respaldos y sincronización:** desde la sección **Respaldo** puedes exportar o importar copias y configurar destinos de sincronización. Las configuraciones y los datos deben revisarse según el perfil activo. Si un perfil tiene un destino Git configurado, una sincronización puede volver a incorporar eventos desde ese destino; quitar la configuración no elimina automáticamente los eventos ya importados.

## 7. Ubicación de los datos personales

El libro financiero se almacena en **SQLite dentro de los datos privados de la aplicación**, no en el servidor de producción. El identificador del paquete de esta versión es `com.davidapm.cuentas-claras`.

| Plataforma | Directorio de datos habitual |
|---|---|
| Windows | `%APPDATA%\com.davidapm.cuentas-claras\` |
| Linux | `~/.local/share/com.davidapm.cuentas-claras/` (o el directorio equivalente indicado por `XDG_DATA_HOME`) |
| Android | Almacenamiento privado interno de la aplicación, administrado por Android; no es una carpeta de Descargas accesible normalmente mediante un gestor de archivos. |

En Windows y Linux, el directorio contiene, según el perfil y el uso de la aplicación:

```text
com.davidapm.cuentas-claras/
├── cuentas_claras_libro.db         # Libro local / invitado
├── libros_usuarios/
│   └── libro_<id_usuario>.db      # Un libro por usuario autenticado
└── perfil_activo.json             # Metadatos de asignación de perfiles
```

La ubicación exacta puede variar si el sistema operativo tiene configurados directorios de usuario personalizados. En Android, los datos se almacenan bajo el espacio privado asociado al paquete de la aplicación; la ruta interna exacta la determina el sistema.

**Precaución:** no muevas, edites ni elimines archivos `.db`, `-wal`, `-shm` o `perfil_activo.json` mientras la aplicación esté abierta. Para respaldar o migrar libros, utiliza las funciones de exportación/importación integradas en Cuentas Claras.

## 8. Actualización a una versión posterior

Para actualizar Cuentas Claras sin perder el libro local:

1. Abre la versión actual y **exporta una copia de seguridad** de los perfiles que quieras conservar.
2. Cierra completamente la aplicación.
3. Descarga el instalador de la versión posterior desde su Release oficial, para el mismo sistema operativo.
4. Instálalo **sobre la versión existente**. Evita desinstalar previamente, especialmente en Android.
5. Abre la versión nueva y comprueba que los datos siguen presentes en el perfil correspondiente.

La actualización normal está diseñada para conservar los datos almacenados en el directorio de usuario. Un cambio de equipo, una instalación limpia o una desinstalación pueden necesitar restaurar un respaldo. En Android, para instalar una actualización encima de otra, debe respetarse la identidad del paquete y la firma de la aplicación.

## 9. Problemas frecuentes

| Problema | Qué comprobar |
|---|---|
| Windows muestra una advertencia de SmartScreen. | Comprueba el origen oficial y la suma SHA-256; esta versión no utiliza firma comercial de Windows. |
| Windows informa que falta WebView2. | Instala el runtime oficial Microsoft Edge WebView2 y vuelve a iniciar la aplicación. |
| Linux informa de dependencias faltantes. | Usa `sudo apt install ./archivo.deb` en una distribución compatible y verifica que estén disponibles los paquetes de WebKitGTK. |
| Linux rechaza el archivo por arquitectura. | Ejecuta `dpkg --print-architecture`; el `.deb` publicado es `amd64`. |
| Android rechaza la instalación. | Revisa el permiso de instalación desde esa fuente, la compatibilidad, el espacio y la firma de una instalación previa. |
| No se puede iniciar sesión o sincronizar grupos. | Comprueba tu conexión y la disponibilidad del servidor remoto; las funciones personales deben seguir operativas sin conexión. |
| No aparecen movimientos al cambiar de usuario. | Comprueba qué perfil está activo: cada usuario tiene su propio libro SQLite. |
| Aparecen movimientos tras sincronizar un respaldo. | Comprueba el destino de sincronización configurado en ese perfil; pueden haberse restaurado eventos de dicho destino. |
| Vas a cambiar de equipo. | Exporta una copia desde la sección Respaldo y restáurala en el nuevo dispositivo. |

## 10. Licencia y soporte del proyecto

Cuentas Claras se publica con licencia **Apache 2.0**. Consulta los archivos `LICENSE` y `THIRD-PARTY-NOTICES` incluidos en el Release.

- **Repositorio del proyecto:** https://github.com/CI3715/Grupo-3---RumExecute
- **Versión documentada:** https://github.com/CI3715/Grupo-3---RumExecute/releases/tag/v1.0.1
- **Decisión sobre el servidor de producción:** [`docs/adr/ADR-010-despliegue-servidor-produccion-https.md`](adr/ADR-010-despliegue-servidor-produccion-https.md)

---

**Nota:** el manual describe los instaladores efectivamente publicados para `v1.0.1`. No garantiza compatibilidad con sistemas operativos o arquitecturas distintas a las indicadas; las instrucciones y nombres de archivos pueden variar en futuros Releases.
