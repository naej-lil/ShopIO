# Usuarios · Perfil, preferencias y planes guardados

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `usuarios/cuenta`, `planificador/plan-semanal` |

## Resumen
Un usuario con sesión guarda su hogar (personas), su código postal, su supermercado preferido, las comidas que suele planificar y sus restricciones. El planificador sale relleno con esos valores. También puede guardar planes y volver a verlos.

## Criterios de aceptación
- **CA1** — `GET /api/me` devuelve el usuario y su perfil. Un usuario nuevo tiene los valores por defecto: 2 personas, comida y cena, sin restricciones, modo `multi`.
- **CA2** — `PUT /api/me/profile` guarda `household_size` (1–12), `postal_code` (5 dígitos o vacío), `preferred_store` (cadena válida o vacío), `meals`, `diets`, `allergens` y `excluded_products`. Si algo no es válido: `422`.
- **CA3** — `POST /api/me/plans {name, request}` recalcula el plan en el servidor (nunca se confía en un plan enviado por el cliente) y lo guarda. Devuelve el plan guardado.
- **CA4** — `GET /api/me/plans` lista los planes del usuario, del más reciente al más antiguo. `GET /api/me/plans/{id}` devuelve uno. Un plan de otro usuario devuelve `404`.
- **CA5** — Todas las rutas `/api/me*` requieren sesión (`401` si no la hay).
- **CA6** — En la web, con sesión iniciada, el asistente del planificador sale relleno con el perfil, y en el resultado aparece "Guardar plan".

## Diseño técnico
- **Datos (`migrations/0003_usuarios.sql`):** `profiles(user_id pk, household_size, postal_code, preferred_store, meals, diets, allergens, excluded_products)` y `saved_plans(id, user_id, name, request jsonb, plan jsonb, created_at)`.
- **Controller:** `profile_controller`.
- **Frontend:** página `/perfil` (datos, preferencias y planes guardados) y `/plan?id=…`.

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1–CA5 | `apps/api/tests/profile.rs` |
| CA6 | `PlannerWizard.test.tsx` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial |
