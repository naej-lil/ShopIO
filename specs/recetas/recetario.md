# Recetas · Recetario

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `catalogo/productos-y-precios`, `planificador/plan-semanal` |

## Resumen
Recetas sencillas y caseras guardadas en la base de datos, con ingredientes estructurados (producto genérico + cantidad), raciones, tiempo, dificultad, comidas en las que encajan, pasos y atribución de licencia. Las dietas y los alérgenos de una receta **se calculan a partir de sus ingredientes**.

## Criterios de aceptación
- **CA1** — `GET /api/recipes` devuelve las recetas (resumen) ordenadas por nombre. Filtros opcionales: `q`, `meal`, `diet`.
- **CA2** — `GET /api/recipes/{slug}` devuelve la receta completa con ingredientes escalados a `people` (por defecto, sus raciones base) y su coste estimado en la cadena más barata.
- **CA3** — Una receta es **vegetariana** si ningún ingrediente es carne ni pescado; **vegana** si ningún ingrediente es de origen animal; **sin gluten** si ningún ingrediente contiene gluten.
- **CA4** — Los alérgenos de una receta son la unión de los alérgenos de sus ingredientes.
- **CA5** — Cada receta guarda su fuente, autor, licencia y URL. La web muestra la atribución.
- **CA6** — Un slug inexistente devuelve `404 not_found`.

## Contenido inicial
Las recetas iniciales son **originales de ShopIO** (licencia CC BY 4.0, autor "ShopIO"). Las que se importen después solo podrán venir de fuentes con licencia compatible (ver `CONTEXT.md` §4.3).

## Diseño técnico

### Datos (`migrations/0002_recetas.sql`)
- `recipes(id slug, name, icon, description, servings, minutes, difficulty ['facil'|'media'], meals text[], steps text[], source, author, license, source_url)`
- `recipe_ingredients(recipe_id, product_id, quantity, note)`: `quantity` en la unidad del producto, para las raciones base.

### Contrato HTTP
| Método | Ruta | Query | Response |
|---|---|---|---|
| GET | `/api/recipes` | `q?`, `meal?`, `diet?` | `RecipeSummaryView[]` |
| GET | `/api/recipes/{slug}` | `people?` | `RecipeDetailView` |

### Backend
- **Model:** `models::recipe` (`Recipe`, `Diet`, `diets()`, `allergens()`, escalado).
- **View:** `views::recipe_view`.
- **Controller:** `controllers::recipe_controller`.

### Frontend
- Páginas `/recetas` (lista con filtros) y `/receta?slug=…` (detalle con `Stepper` de personas).

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1, CA2, CA6 | `apps/api/tests/recipes.rs` |
| CA3, CA4 | `models::recipe::tests` |
| CA5 | `RecipeDetail.test.tsx` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial con recetas originales |
