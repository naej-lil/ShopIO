# DESIGN.md — Sistema de diseño de ShopIO

Fuente de verdad del diseño visual y de interacción de ShopIO. Si algo de la interfaz cambia, se cambia **primero aquí** y después en el código.

- Los tokens están implementados en [`apps/web/src/styles/global.css`](apps/web/src/styles/global.css) (bloque `@theme` de Tailwind v4). Los nombres de este documento y los del CSS son los mismos.
- Los componentes viven en `apps/web/src/views/components/`. Los básicos y reutilizables están en `views/components/ui/`.
- El comportamiento funcional (qué hace cada pantalla) está en [`specs/`](specs/README.md). Este documento define solo **cómo se ve y cómo se usa**.

---

## 0. Para quién diseñamos

ShopIO lo usan **adolescentes que empiezan a hacer la compra, amas y amos de casa y cualquier familia** que quiera gastar menos. Muchos no son expertos en tecnología y lo usarán desde el móvil, a menudo con prisa o con una mano ocupada.

Por eso la interfaz tiene que sentirse como **una ayuda de confianza**, no como una herramienta técnica:

- **Familiar:** patrones que ya conocen de las apps que usan a diario (barra inferior, tarjetas, botones grandes).
- **Amigable:** colores cálidos, esquinas redondeadas, iconos claros de comida y un tono cercano, como el de un vecino que te da un consejo.
- **Sencilla:** una decisión por pantalla, sin jerga ("precio por kilo", no "precio unitario normalizado"), con valores por defecto sensatos para que se pueda avanzar sin pensar.

## 1. Principios

1. **El precio manda.** El precio más barato siempre es lo más visible de la pantalla.
2. **Una cosa cada vez.** Los formularios largos se dividen en pasos cortos (el planificador es un asistente).
3. **Siempre con algo útil.** Los valores por defecto (2 personas, 7 días, comida y cena) permiten obtener un resultado con un solo toque.
4. **Coherencia por tokens.** Ningún componente usa colores de la paleta directamente. Cambiar la marca es tocar un solo archivo.
5. **Accesible por defecto.** WCAG 2.2 AA: contraste, foco visible, áreas táctiles grandes y que todo funcione con teclado.
6. **Mobile first.** Se diseña para 360 px y se amplía hacia arriba.

## 2. Color

### Marca
| Token | Valor | Uso |
|---|---|---|
| `primary` | emerald-700 | Botones principales, enlaces, pestaña activa |
| `primary-hover` | emerald-800 | Hover y pulsado |
| `primary-soft` | emerald-50 | Fondos seleccionados, chips activos |
| `on-primary` | white | Texto sobre `primary` (contraste 5.5:1) |
| `accent` | amber-300 | Etiqueta "Más barato", destacados de ahorro |
| `accent-soft` | amber-50 | Fondo de la oferta ganadora |
| `on-accent` | stone-900 | Texto sobre `accent` |

### Superficies y texto
| Token | Valor | Uso |
|---|---|---|
| `canvas` | #fffaf3 (crema) | Fondo de la página: más cálido que el blanco |
| `surface` | white | Tarjetas |
| `surface-muted` | stone-100 | Zonas secundarias, inputs deshabilitados |
| `border` | stone-200 | Bordes y separadores |
| `fg` | stone-800 | Texto principal |
| `fg-muted` | stone-600 | Texto secundario |

### Estados
Siempre en pareja: fondo `*-soft` con texto del color base.

| Estado | Texto | Fondo | Uso |
|---|---|---|---|
| Éxito | `success` | `success-soft` | Dentro de presupuesto, operación correcta |
| Aviso | `warning` | `warning-soft` | Te pasas un poco del presupuesto, datos de ejemplo |
| Error | `danger` | `danger-soft` | Errores, fuera de presupuesto |
| Neutro | `neutral` | `neutral-soft` | Cargando, información |

### Supermercados
Cada cadena tiene un color para reconocerla de un vistazo: `store-mercadona` (teal-700), `store-carrefour` (blue-700) y `store-dia` (rose-700). Se usan en el punto o la inicial junto al nombre, **siempre acompañados del nombre escrito**. No se usan logotipos ni se imita la identidad de marca de las cadenas.

El color nunca es el único indicador: cada estado lleva también texto o icono.

## 3. Tipografía

- **Familia:** **Nunito** (variable, autoalojada con `@fontsource-variable/nunito`): redondeada, cercana y muy legible en móvil.
- **Tamaño mínimo:** 16 px (`text-base`) en el texto de lectura. `text-sm` solo en metadatos y etiquetas.

| Rol | Clase | Uso |
|---|---|---|
| Display | `text-3xl sm:text-4xl font-extrabold tracking-tight` | Saludo de la portada |
| H1 | `text-2xl sm:text-3xl font-extrabold` | Título de página |
| H2 | `text-xl font-bold` | Secciones |
| H3 | `text-lg font-bold` | Tarjetas |
| Cuerpo | `text-base` | Texto general |
| Pequeño | `text-sm` | Metadatos, chips, etiquetas |
| Precio | `font-extrabold tabular-nums` | Todos los precios |

Solo hay un `h1` por página y no se saltan niveles de encabezado.

## 4. Iconos

- **Nunca emojis.** Todos los iconos son **SVG de [Lucide](https://lucide.dev)** (`lucide-react`, licencia ISC).
- Se usan solo a través del componente `Icon` (`views/components/ui/Icon.tsx`), que recibe el nombre del icono (`"carrot"`, `"fish"`…). La base de datos guarda ese nombre en la columna `icon` de categorías, productos y recetas. Si el nombre no es conocido, se muestra `package`.
- **Tamaños:** 20 px en línea con texto, 24 px en navegación y botones, y 32–40 px dentro de un círculo `primary-soft` como "avatar" de productos y recetas.
- Trazo de 2 px (el de Lucide por defecto) y `currentColor`, para que hereden el color del texto.
- Los iconos decorativos llevan `aria-hidden`. Si un icono es el único contenido de un botón, el botón lleva `aria-label`.

## 5. Espaciado, forma y layout

- **Radios:** `rounded-card` (20 px) en tarjetas, `rounded-2xl` en botones e inputs y `rounded-full` en chips y badges.
- **Sombra:** `shadow-card` (suave y cálida) en tarjetas. Nada de sombras duras.
- **Espaciado:** escala de Tailwind. Tarjetas con `p-4` (móvil) / `p-6`, separación entre bloques `gap-4` / `gap-6`.
- **Contenedor:** `max-w-5xl mx-auto px-4`.
- **Navegación:**
  - **Móvil:** barra inferior fija con 5 pestañas (Inicio, Comparar, Planificar, Recetas, Perfil), cada una con icono y texto. El contenido deja `pb-24` para no quedar tapado.
  - **Escritorio (`md`+):** cabecera superior con el logo y las mismas 5 secciones.

## 6. Componentes

Un componente nuevo se documenta aquí en el mismo commit en que se crea.

### Básicos (`views/components/ui/`)
| Componente | Variantes y reglas |
|---|---|
| **Button** | `primary` (relleno verde), `secondary` (borde), `ghost` (solo texto). Alto mínimo 48 px, `rounded-2xl`, `font-bold`. Siempre empieza por un verbo. |
| **Icon** | Envoltorio de Lucide por nombre (sección 4). |
| **IconBubble** | Icono dentro de un círculo `primary-soft` (o `accent-soft`), 48 px o 64 px. Es el "avatar" de productos y recetas. |
| **Card** | `bg-surface rounded-card shadow-card`. Contenedor de casi todo. |
| **Chip** | Opción conmutable (`aria-pressed`). Inactivo: borde. Activo: `primary-soft` con borde `primary` e icono `circle-check`. Se usa en dietas, comidas y categorías. |
| **Stepper** | Número con botones − y + de 48 px (personas, días). Texto grande en el centro. |
| **TextField** | Etiqueta siempre visible encima (nunca solo placeholder), `rounded-2xl`, alto 48 px, error debajo en `danger`. |
| **Badge** | Píldora pequeña de estado (ver la paleta de estados). `role="status"` si anuncia un cambio. |
| **StoreTag** | Punto de color de la cadena + nombre. |
| **Price** | Formatea céntimos a `1,25 €` (formato español). Variante grande para totales. |
| **Notice** | Aviso en caja (`warning-soft`/`neutral-soft`) con icono. Se usa para "precios de ejemplo". |
| **EmptyState** | Icono grande en círculo suave + frase + acción. Ninguna lista vacía se queda en blanco. |
| **Skeleton** | Bloques `surface-muted` con pulso (sin animación si `prefers-reduced-motion`). `SkeletonList` lleva `role="status"` con texto para lectores de pantalla. |

### De producto
| Componente | Descripción |
|---|---|
| **ProductCard** | Icono + nombre + lista de precios por supermercado ordenada. La fila más barata lleva fondo `accent-soft` y la etiqueta "Más barato" (`accent`). Muestra también el precio por kilo/litro. |
| **RecipeCard** | Icono grande, nombre, minutos y dificultad, y etiquetas de dieta. |
| **PlanSummary** | Total grande, coste por persona y día, estado del presupuesto y ahorro. |
| **ShoppingList** | Lista agrupada por supermercado, con casillas para ir marcando lo comprado. Al final, los básicos que hay que tener en casa. |
| **PlanMenu** | Tarjeta por día con sus comidas; cada receta enlaza a su ficha con las personas del plan. |
| **StoreComparison** | Total si se compra todo en cada cadena, o los productos que le faltan. |
| **PlannerWizard** | Asistente de 3 pasos con barra de progreso ("Paso N de 3"): presupuesto y personas → comidas y preferencias → supermercado. |
| **DemoNotice** | `Notice` de aviso mientras los precios sean de ejemplo. Va en el layout, encima de todo el contenido. |
| **HealthBadge** | Estado de la API (página técnica). |

## 7. Interacción y accesibilidad

- **Foco visible siempre:** contorno de 3 px `primary` (global en `global.css`).
- **Contraste:** mínimo 4.5:1 en texto y 3:1 en elementos de interfaz.
- **Áreas táctiles:** mínimo 48×48 px.
- **Carga:** *skeletons* con la forma del contenido, nunca una pantalla en blanco. Los botones que envían muestran "Calculando…" y quedan deshabilitados.
- **Errores:** junto a donde ocurren, en lenguaje llano y con una acción para resolverlos ("Revisa tu conexión y vuelve a intentarlo").
- **Movimiento:** transiciones de 150–200 ms y se respeta `motion-reduce:`.
- **Interactividad:** las páginas son HTML estático de Astro; solo se hidratan las islas necesarias.

## 8. Tono y textos

- Español, **tuteo**, cercano y positivo: "¡Ahorras 12,40 €!", "Vamos a planificar tu semana".
- Frases cortas. Los botones empiezan por un verbo: "Buscar", "Crear mi plan", "Guardar plan".
- Nada de jerga: "precio por kilo", "lo más barato", "te sobran 5 €".
- Los iconos ayudan a reconocer (leche para lácteos, zanahoria para verduras, carrito para la compra), pero nunca sustituyen al texto.
- Los errores no culpan: "No hemos podido cargar los precios", no "Error 500".

## Decisiones abiertas

| Tema | Estado |
|---|---|
| Modo oscuro | Pendiente (los tokens ya lo permiten) |
| Ilustraciones propias | Pendiente: de momento, iconos Lucide |
| Logotipo | Pendiente: de momento, el wordmark "ShopIO" con el icono de cesta |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial: tokens de color y tipografía, Badge de estado |
| 2026-12-21 | Identidad amigable y familiar: público objetivo, verde albahaca + acento amarillo, fondo crema, Nunito, navegación inferior y catálogo de componentes |
| 2026-12-21 | Iconos SVG de Lucide en lugar de emojis |
| 2026-12-21 | Primera interfaz completa: IconBubble, Skeleton, PlanMenu, StoreComparison, PlannerWizard y DemoNotice |
