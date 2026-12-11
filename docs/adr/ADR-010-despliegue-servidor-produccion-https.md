# ADR-010: Despliegue del servidor backend en producción con HTTPS y configuración de cliente

- **Estado:** Aceptado
- **Contexto:** Entrega 10 (`[E10-M2.2]`, `[E10-M2.3]`, `RES-04`, `RNF-06`, `INV-16`)
- **Fecha:** 2026-12-09

## Contexto

En las Entregas 5 a 9, el servidor colaborativo (FastAPI) se ejecutaba únicamente en entorno local (`http://127.0.0.1:8000`) conectado a PostgreSQL mediante Docker o instancia externa. Para la Entrega 10 (producto completo publicado mediante instaladores `.msi`, `.deb` y `.apk`), la aplicación instalada en máquinas limpias de usuarios y evaluadores debe conectarse a un servidor real desplegado en producción sobre **HTTPS** (`RNF-06`), alojado en un proveedor con nivel gratuito (`RES-04`), sin agregar nuevos endpoints y garantizando que el libro personal y los 3 informes continúen operando al 100% cuando el servidor esté inaccesible o sin conexión.

## Decisión

1. **Proveedor de aplicación HTTP — Render (Web Service con runtime nativo de Python):**
   - Se despliega la carpeta `servidor/` de forma continua desde GitHub en **Render** (capa gratuita), bajo el dominio fijo `https://grupo-3-rumexecute.onrender.com`.
   - Render gestiona automáticamente el certificado TLS/HTTPS para todo el tráfico entrante (`RNF-06`) y expone un *Health Check* en `GET /ping`.
   - Se elige el runtime nativo de Python (`pip install -r requirements.txt` y `uvicorn main:app --host 0.0.0.0 --port $PORT`) en lugar de contenedor Docker para acelerar despliegues y mantener simplicidad operativa.
   - No se agregan nuevos endpoints: permanecen únicamente `/ping`, `/usuarios`, `/sesiones`, `/amistades`, `/grupos` y `/cambios`.

2. **Persistencia — PostgreSQL administrado en Supabase:**
   - La base de datos social (`usuarios`, `amistades`, `grupos`, `miembros_grupo`, `gastos_compartidos`, `cuotas_gastos`, `eventos_cambio_usuario` y `claves_idempotencia_gastos`) se conecta mediante `DATABASE_URL` hacia PostgreSQL en Supabase (`sslmode=require`), junto con `JWT_SECRET` configurada exclusivamente como variable de entorno en Render.
   - Se mantiene intacto el invariante `INV-16` / `RES-02`: ninguna tabla personal (cuentas, saldos, movimientos privados, categorías o presupuestos) sale del almacenamiento SQLite local del dispositivo.

3. **Configuración en el cliente en tiempo de compilación (`CUENTAS_CLARAS_API_URL`):**
   - En Rust/Tauri (`front_end/src-tauri/src/infraestructura/config_api.rs`), todas las peticiones HTTP (`ping_servidor`, `cliente_auth`, `cliente_sync`) centralizan la resolución de la URL base leyendo variables de entorno y `option_env!("CUENTAS_CLARAS_API_URL")` en tiempo de compilación, con valor por defecto `https://grupo-3-rumexecute.onrender.com` (nunca `localhost`).
   - En Next.js (`front_end/src/services/configApi.ts` y `front_end/.env.production`), el cliente web/webview usa `NEXT_PUBLIC_CUENTAS_CLARAS_API_URL` con el mismo valor HTTPS por defecto y normalización de barras finales.

## Alternativas consideradas

1. **Railway:** se descarta como proveedor principal porque su nivel gratuito funciona mediante créditos limitados con expiración mensual, lo que arriesga la disponibilidad del servicio tras la entrega y durante la defensa final (`RES-04`).
2. **Fly.io:** se descarta por requerir verificación de tarjeta bancaria incluso en el tier gratuito y exigir mayor configuración de máquina/volúmenes (`fly.toml`) que un Web Service administrado como Render.
3. **Vercel Serverless Functions:** se descarta porque el backend está diseñado como aplicación ASGI monolítica en FastAPI con SQLAlchemy conectado a PostgreSQL mediante pool persistente (`pool_pre_ping=True`) y ciclo de vida `lifespan`, modelo incompatible sin refactorización con funciones *serverless* efímeras.
4. **Exponer una PC local mediante túnel temporal (`ngrok` o similar):** se descarta porque las URLs gratuitas cambian entre sesiones y dependen de un equipo encendido, violando la disponibilidad y repetibilidad del flujo de publicación (`RES-03`, `ESC-11`).

## Consecuencias

- **Cero costo y HTTPS garantizado:** el equipo obtiene un endpoint HTTPS estable entre redesploys (`https://grupo-3-rumexecute.onrender.com`) sin tarjeta ni configuración manual de certificados TLS.
- **Tolerancia a *cold start*:** en el plan gratuito de Render, el contenedor entra en suspensión tras ~15 minutos sin tráfico y tarda ~30–50 segundos en responder la primera solicitud tras despertar; las funciones locales y los 3 informes no se bloquean porque operan contra SQLite local, y los clientes HTTP usan timeouts explícitos y avisos claros cuando no hay conexión.
- **Separación estricta de secretos:** `DATABASE_URL` y `JWT_SECRET` permanecen únicamente en las variables de entorno del proveedor y nunca se incluyen en los instaladores ni en el repositorio público.
