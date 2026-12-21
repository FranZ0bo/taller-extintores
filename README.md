# Control de Taller de Extintores

Aplicación web colaborativa en tiempo real para la gestión y seguimiento de tandas de mantenimiento, recarga y baja de extintores en taller, lista para usarse desde celulares y PCs en cualquier red de internet.

## Stack Técnico

- **Backend:** Rust (`Axum 0.8` + `Tokio`)
- **Base de datos:** `SQLite` con `SQLx` (migraciones versionadas en `migrations/`, modo WAL y parámetros `$1..$n` listos para migrar a PostgreSQL)
- **Tiempo real:** `WebSockets` (`/ws`) sobre `wss://` o `ws://` con reconexión automática y resincronización
- **Seguridad para Internet:** Clave compartida del taller (`ACCESS_CODE`) con sesiones persistentes en SQLite y cookie `HttpOnly; SameSite=Lax` válida por 30 días
- **Frontend:** HTML5 + CSS responsivo + JavaScript modular + soporte PWA instalable en pantalla de inicio de celulares

---

## Cómo usar desde celulares en cualquier red de Internet

### Opción 1: Inmediata desde esta PC con Cloudflare Tunnel (gratis, sin abrir puertos)

```powershell
.\iniciar_internet.ps1
```

Este script:
1. Genera automáticamente una clave segura `ACCESS_CODE` en `.env` (puedes cambiarla cuando quieras).
2. Inicia el servidor Rust en el puerto `3000`.
3. Abre un túnel HTTPS seguro con `tools\cloudflared.exe` y te muestra un enlace `https://....trycloudflare.com` que funciona desde cualquier celular (4G/5G/Wi-Fi).

> **URL fija permanente gratis (opcional):** Si deseas que el enlace no cambie al reiniciar la PC, crea un túnel gratuito en Cloudflare Zero Trust, coloca tu token en `CLOUDFLARE_TUNNEL_TOKEN` dentro de `.env` y ejecuta de nuevo `.\iniciar_internet.ps1`.

### Opción 2: Servidor en la nube 24/7 (sin depender de tener la PC encendida)

El proyecto incluye [Dockerfile](Dockerfile), [fly.toml](fly.toml) y [render.yaml](render.yaml) listos con disco persistente `/data` para SQLite:

- **Fly.io:**
  ```powershell
  fly launch --no-deploy
  fly volumes create taller_data --size 1
  fly secrets set ACCESS_CODE="tu-clave-del-taller"
  fly deploy
  ```
- **Render:** conecta el repositorio usando `render.yaml` (Blueprint).

### Opción 3: Solo red local del taller (Wi-Fi)

```powershell
.\iniciar_taller.ps1
```

### Instalar en el celular como app (PWA)

Abre el enlace HTTPS desde Chrome (Android) o Safari (iPhone), inicia sesión una vez con `ACCESS_CODE` y elige **Agregar a pantalla de inicio**.

---

## Variables de entorno (`.env`)

Puedes copiar `.env.example` a `.env`:

- `DATABASE_URL`: ruta SQLite (por defecto `sqlite://taller_extintores.db`)
- `BIND_ADDR`: dirección y puerto (por defecto `0.0.0.0:3000`, o `0.0.0.0:$PORT` en la nube)
- `FRONTEND_DIR`: carpeta del frontend (por defecto `frontend`)
- `ACCESS_CODE`: clave de acceso del taller; si está vacía, la app entra sin pantalla de clave (recomendado solo en red local privada)
- `CLOUDFLARE_TUNNEL_TOKEN`: token opcional de Cloudflare Named Tunnel para dominio permanente
- `RUST_LOG`: nivel de logs

## Pruebas automatizadas

```powershell
cargo test
```
