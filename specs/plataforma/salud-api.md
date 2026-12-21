# Plataforma · Salud de la API

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | — |

## Resumen
La API expone un endpoint de salud que usan los pipelines, el balanceador y la web para saber si el servicio está vivo y qué versión hay desplegada. Esta spec también fija el formato común de los errores de la API.

## Historias de usuario
- Como operador, quiero consultar un endpoint de salud para saber si la API está en marcha y qué versión corre.
- Como cliente de la tienda, quiero ver si el servicio está disponible.

## Criterios de aceptación
- **CA1** — *Dado* que la API está arrancada, *cuando* se hace `GET /api/health`, *entonces* responde `200` con `{ "status": "ok", "version": "<versión del crate>" }`.
- **CA2** — *Dada* una ruta inexistente bajo `/api`, *cuando* se pide, *entonces* responde `404` con `{ "error": "not_found", "message": … }`.
- **CA3** — *Dado* que la API responde, *cuando* carga la página de inicio, *entonces* se muestra "API operativa · v<versión>".
- **CA4** — *Dado* que la API no responde, *cuando* carga la página de inicio, *entonces* se muestra "API no disponible".

## Fuera de alcance
- Comprobar la conexión con la base de datos.

## Diseño técnico

### Contrato HTTP
| Método | Ruta | Request | Response | Errores |
|---|---|---|---|---|
| GET | `/api/health` | — | `200 HealthView` | — |
| * | `/api/*` desconocida | — | — | `404 ErrorView` |

`ErrorView { error, message }` es el formato de **todos** los errores de la API (`AppError` en `apps/api/src/error.rs`). Los 5xx devuelven `"error interno"` y no filtran detalles.

### Backend (`apps/api`)
- **Model:** `models::health::Health`.
- **View:** `views::health_view::HealthView` y `views::error_view::ErrorView`, exportadas a TS.
- **Controller:** `controllers::health_controller::show`.

### Frontend (`apps/web`)
- **Model:** `models/health.ts` → `fetchHealth()`.
- **Controller:** `controllers/useHealth.ts` → `HealthState` (`loading` | `up` | `down`).
- **View:** `views/components/HealthBadge.tsx` (componente *Badge de estado* de [DESIGN.md](../../DESIGN.md)), montado en `pages/index.astro` a través de `HealthStatus.tsx`.

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1 | `apps/api/tests/health.rs::get_health_returns_ok_and_version` |
| CA2 | `apps/api/tests/health.rs::unknown_route_returns_json_404` |
| CA3 | `HealthBadge.test.tsx` · `e2e/home.spec.ts` "muestra la versión…" |
| CA4 | `HealthBadge.test.tsx` · `e2e/home.spec.ts` "avisa cuando…" |

## Historial
| Fecha | Cambio | PR |
|---|---|---|
| 2026-12-21 | Versión inicial | commit inicial |
| 2026-12-21 | Migrada al formato por secciones | `docs/specs-por-secciones` |
