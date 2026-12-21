# 001 — Plan técnico

## Contrato HTTP
| Método | Ruta | Response 200 | Errores |
|---|---|---|---|
| GET | `/api/health` | `HealthView` | — |
| * | `/api/*` desconocida | — | `404 ErrorView` |

## Backend (apps/api)
- **Model:** `models::health::Health` — estado y versión.
- **View:** `views::health_view::HealthView`, `views::error_view::ErrorView` (exportadas a TS con ts-rs).
- **Controller:** `controllers::health_controller::show`.

## Frontend (apps/web)
- **Model:** `models/health.ts` → `fetchHealth()` usando el tipo generado `HealthView`.
- **Controller:** `controllers/useHealth.ts`.
- **View:** `views/components/HealthBadge.tsx`, usado en `pages/index.astro`.

## Tests
| Criterio | Test |
|---|---|
| CA1 | `apps/api/tests/health.rs::get_health_returns_ok_and_version` |
| CA2 | `apps/api/tests/health.rs::unknown_route_returns_json_404` |
| CA3 | `HealthBadge.test.tsx` — "muestra API operativa" |
| CA4 | `HealthBadge.test.tsx` — "muestra API no disponible" |
