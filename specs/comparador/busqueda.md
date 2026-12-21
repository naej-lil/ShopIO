# Comparador · Búsqueda y comparación de precios

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `catalogo/productos-y-precios` |

## Resumen
El usuario busca productos, filtra por categoría, rango de precio y supermercado, y ve, para cada producto, sus precios en todas las cadenas ordenados de más barato a más caro, con el más barato destacado.

## Historias de usuario
- Como persona que hace la compra, quiero buscar "leche" y ver en qué supermercado está más barata.
- Como persona con un presupuesto ajustado, quiero ver solo los productos de menos de 2 €.

## Criterios de aceptación
- **CA1** — *Cuando* busco `q=leche`, *entonces* aparecen los productos cuyo nombre genérico o comercial contiene "leche", sin importar mayúsculas ni acentos.
- **CA2** — *Dado* un producto, *entonces* sus ofertas vienen ordenadas por **precio por kilo/litro/unidad** ascendente (así se comparan bien formatos distintos), y la primera lleva `is_cheapest = true`. Si hay empate, todas las empatadas lo llevan.
- **CA3** — *Cuando* filtro por `category`, *entonces* solo aparecen productos de esa categoría.
- **CA4** — *Cuando* indico `min_price` y/o `max_price` (en céntimos), *entonces* solo aparecen productos con al menos una oferta cuyo precio de envase (lo que pagas en caja) está dentro del rango (ambos extremos incluidos).
- **CA5** — *Cuando* filtro por `store`, *entonces* solo aparecen productos que esa cadena vende, pero se siguen mostrando todas sus ofertas para poder comparar.
- **CA6** — *Dada* una búsqueda sin resultados, *entonces* la web muestra un estado vacío con una sugerencia ("Prueba con otra palabra").
- **CA7** — Los resultados vienen ordenados por categoría y nombre, con un máximo de 60.
- **CA8** — Cada oferta muestra su precio por kilo/litro/unidad.

## Diseño técnico

### Contrato HTTP
| Método | Ruta | Query | Response | Errores |
|---|---|---|---|---|
| GET | `/api/products` | `q?`, `category?`, `store?`, `min_price?`, `max_price?` | `ProductComparisonView[]` | `422` si `min_price > max_price` |

### Backend
- **Model:** `Catalog::load` carga el catálogo y `models::comparison::search` filtra en memoria (función pura, sin acentos ni mayúsculas). `models::comparison::rank_offers` ordena y marca `is_cheapest`. Con miles de productos sigue siendo rápido; si crece mucho, se pasará a SQL sin cambiar el contrato.
- **View:** `ProductComparisonView { id, name, icon, category_id, unit, offers: OfferView[] }`.
- **Controller:** `catalog_controller::search`.

### Frontend
- **Model:** `models/catalog.ts` → `searchProducts(filters)`.
- **Controller:** `controllers/useProductSearch.ts` (con *debounce* de 300 ms).
- **View:** página `/comparar` con `SearchBar`, `Chip` de categorías, rango de precio, `StoreTag` y `ProductCard`.

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1–CA5, CA7 | `models::comparison::tests` |
| CA1, CA4 (HTTP), errores | `apps/api/tests/products.rs` |
| CA6, CA8 | `ProductCard.test.tsx`, `ComparePage.test.tsx` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial |
