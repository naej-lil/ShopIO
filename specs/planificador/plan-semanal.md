# Planificador · Plan de compra y menú

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `recetas/recetario`, `catalogo/productos-y-precios`, `usuarios/perfil-y-preferencias` |

## Resumen
La funcionalidad principal de ShopIO. El usuario indica presupuesto, personas, días, qué comidas planificar, sus restricciones y si quiere comprar en varios supermercados o en uno solo. ShopIO devuelve un menú por días, la lista de la compra (indicando dónde comprar cada cosa), el coste total y cuánto costaría la misma compra en cada cadena.

## Historias de usuario
- Como madre o padre de familia, quiero saber qué cocinar esta semana para 4 personas con 60 €.
- Como estudiante, quiero un plan de 5 días para mí solo y saber si me llega con 25 €.
- Como persona celíaca, quiero que nunca me proponga recetas con gluten.

## Entrada (`PlanRequestView`)
| Campo | Tipo | Validación | Por defecto (web) |
|---|---|---|---|
| `budget_min_cents` | entero | ≥ 0 | 0 |
| `budget_max_cents` | entero | > 0, ≥ min | 6000 |
| `people` | entero | 1–12 | 2 |
| `days` | entero | 1–14 | 7 |
| `meals` | `Meal[]` | 1–4 de `desayuno`, `comida`, `merienda`, `cena` | `[comida, cena]` |
| `diets` | `Diet[]` | `vegetariana`, `vegana`, `sin_gluten` | `[]` |
| `allergens` | `string[]` | ids de alérgenos | `[]` |
| `excluded_products` | `string[]` | ids de productos | `[]` |
| `store_mode` | `"multi"` / `"single"` | si es `single`, `store` obligatorio | `multi` |
| `store` | `string?` | id de cadena | — |

## Criterios de aceptación
- **CA1** — *Dada* una petición válida, *entonces* el plan tiene `days × meals.len()` huecos, cada uno con una receta apta para esa comida.
- **CA2** — Ninguna receta del plan incumple las dietas, alérgenos o productos excluidos (**filtro duro**).
- **CA3** — Las cantidades se escalan a `people`: `cantidad × people / raciones_base`, y en la lista se agregan por producto entre todas las recetas.
- **CA4** — La lista de la compra compra **envases enteros**: `ceil(cantidad_total / formato)` envases.
- **CA5** — En modo `multi`, cada producto se compra en la cadena donde cuesta menos la cantidad necesaria. En modo `single`, todo en la cadena elegida, y solo se usan recetas cuyos ingredientes vende esa cadena.
- **CA6** — Los básicos de despensa no suman al coste; se devuelven en `pantry`.
- **CA7** — `store_totals` incluye, para cada cadena, el coste de la misma lista comprada solo allí, o `null` con los productos que le faltan.
- **CA8** — `budget_status` vale `within` si `min ≤ total ≤ max`, `under` si `total < min` y `over` si `total > max`.
- **CA9** — El algoritmo minimiza el coste aprovechando ingredientes compartidos (coste **marginal** con los envases ya comprados) y no repite la misma receta en dos huecos seguidos de la misma comida si hay alternativa.
- **CA10** — Si no hay ninguna receta apta para una comida, responde `422` con un mensaje claro ("No hay recetas de desayuno que cumplan tus preferencias").
- **CA11** — Peticiones inválidas (rangos de la tabla) devuelven `422 validation`.
- **CA12** — La web guía al usuario con un asistente de 3 pasos (Presupuesto y personas → Comidas y preferencias → Supermercado) y muestra el resultado con `PlanSummary`, el menú por días y la `ShoppingList` agrupada por supermercado.

## Algoritmo
1. Filtrar recetas por comida, dietas, alérgenos, excluidos y (en modo `single`) disponibilidad.
2. Para cada hueco en orden (día 1 comida, día 1 cena, día 2…), elegir la receta apta con **menor coste marginal** sobre la lista acumulada, evitando la usada en el mismo tipo de comida el día anterior.
3. Calcular la lista final (envases enteros, mejor cadena por producto), los totales, el coste por cadena y el estado del presupuesto.

Es *greedy* y determinista: la misma entrada da el mismo plan.

## Diseño técnico
- **Model:** `models::planner` (puro, sin BD: recibe `Catalog` y `Vec<Recipe>`). Es la pieza más testeada.
- **View:** `views::plan_view` (`PlanRequestView`, `PlanView`, `PlanDayView`, `ShoppingItemView`, `StoreTotalView`).
- **Controller:** `plan_controller::create` → `POST /api/plans`.
- **Frontend:** página `/planificar`, `controllers/usePlanner.ts`, componentes `PlannerWizard`, `PlanSummary`, `PlanMenu`, `ShoppingList`.

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1–CA10 | `models::planner::tests` |
| CA10, CA11 | `apps/api/tests/plans.rs` |
| CA12 | `PlannerWizard.test.tsx`, `e2e/planner.spec.ts` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial |
