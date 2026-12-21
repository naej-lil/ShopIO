# Catálogo · Productos y precios

| | |
|---|---|
| **Estado** | Implementada (con datos de ejemplo) |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `comparador/busqueda`, `planificador/plan-semanal`, `supermercados/*` (pendiente) |

## Resumen
Modelo de datos con el que trabaja todo ShopIO: supermercados, categorías, **productos genéricos** ("leche entera") y sus **ofertas** en cada cadena (nombre comercial, formato y precio). Las ofertas las rellenarán los adaptadores de `supermercados/`. Mientras no existan, la base de datos lleva **precios de ejemplo**, y la web lo indica siempre.

## Criterios de aceptación
- **CA1** — *Cuando* se pide `GET /api/stores`, *entonces* se devuelven Mercadona, Carrefour y Dia con su id, nombre y color.
- **CA2** — *Cuando* se pide `GET /api/categories`, *entonces* se devuelven las categorías ordenadas, con su icono (nombre de Lucide).
- **CA3** — *Dada* una oferta, *entonces* su precio por kilo/litro/unidad es `precio / formato`, redondeado al céntimo.
- **CA4** — *Mientras* los precios sean de ejemplo, *entonces* `GET /api/catalog/info` devuelve `{ "demo": true }` y la web muestra el aviso "Precios de ejemplo".
- **CA5** — Los productos marcados como **básicos de despensa** (sal, aceite, especias…) no suman al coste del plan; se listan aparte como "lo que necesitas tener en casa".

## Fuera de alcance
- Obtener precios reales (`supermercados/*`).
- Precios por código postal: la columna `zone` existe, pero de momento solo se usa `ES`.

## Diseño técnico

### Modelo de datos (`migrations/0001_catalogo.sql`)
- `stores(id, name, color, position)`
- `categories(id, name, icon, position)`
- `allergens(id, name)`: los 14 de la UE.
- `products(id, name, icon, category_id, unit ['kg'|'l'|'ud'], animal ['none'|'dairy_egg'|'meat'|'fish'], pantry bool)`
- `product_allergens(product_id, allergen_id)`
- `offers(id, store_id, product_id, item_name, package_size, price_cents, zone, updated_at)`: unicidad por (store, product, zone).
- `catalog_meta(key, value)`: `demo = true` mientras los datos sean de ejemplo.

### Contrato HTTP
| Método | Ruta | Response |
|---|---|---|
| GET | `/api/stores` | `StoreView[]` |
| GET | `/api/categories` | `CategoryView[]` |
| GET | `/api/catalog/info` | `CatalogInfoView` |

### Backend
- **Model:** `models::catalog` (`Store`, `Category`, `Product`, `Offer`, `unit_price_cents`).
- **View:** `views::catalog_view`.
- **Controller:** `controllers::catalog_controller`.

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1, CA2, CA4 | `apps/api/tests/catalog.rs` |
| CA4 (aviso en la web) | `e2e/planner.spec.ts` |
| CA3 | `models::catalog::tests` |
| CA5 | `models::planner::tests::pantry_items_do_not_count` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial con datos de ejemplo |
