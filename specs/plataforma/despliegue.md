# Plataforma · Despliegue

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `plataforma/salud-api` |

## Resumen
`main` se despliega en producción en el VPS (Coolify) como **una sola imagen Docker**. La API de Rust sirve `/api/*` y también la web estática de Astro, así que todo va en el mismo origen y no hace falta CORS. La base de datos es un PostgreSQL gestionado por Coolify. `dev` solo se ejecuta en local.

## Criterios de aceptación
- **CA1** — *Dado* `STATIC_DIR` configurado, *cuando* se pide una página de la web (`/`, `/ruta/`), *entonces* la API devuelve su HTML.
- **CA2** — *Dada* una página inexistente, *cuando* se pide, *entonces* responde `404` con `404.html` de la web, y `/api/*` sigue respondiendo normalmente.
- **CA3** — *Dado* un arranque del contenedor, *cuando* la API inicia, *entonces* aplica las migraciones pendientes antes de aceptar peticiones.
- **CA4** — *Dado* el contenedor en marcha, *cuando* Docker comprueba su salud, *entonces* usa `GET /api/health`.

## Diseño técnico
- `Dockerfile` (raíz), en tres etapas: `web` (pnpm + `astro build` con `PUBLIC_API_URL=""`), `api` (`cargo build --release`) y la imagen final (`debian:bookworm-slim`, usuario sin privilegios, `HEALTHCHECK`).
- `routes.rs`: si `state.static_dir` está definido, añade como `fallback_service` un `ServeDir` que responde `404.html` con estado 404.
- `main.rs`: ejecuta `sqlx::migrate!` al arrancar.
- **Coolify:** proyecto `ShopIO`, aplicación desde el repositorio público con rama `main` y *build pack* Dockerfile, puerto 8080. PostgreSQL en el mismo proyecto. Variables: `DATABASE_URL` (URL interna de la base de datos).

## Publicar
```sh
git switch main && git merge --ff-only dev && git push && git switch dev
```
Después se despliega desde Coolify (o automáticamente con el webhook de GitHub).

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1 | `apps/api/tests/static_files.rs::serves_web_pages_when_static_dir_is_set` |
| CA2 | `apps/api/tests/static_files.rs::unknown_page_returns_web_404_and_api_keeps_working` |
| CA3 | Verificado al desplegar (logs del contenedor) |
| CA4 | `HEALTHCHECK` del `Dockerfile` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial |
