# DESIGN.md — Sistema de diseño de ShopIO

Fuente de verdad del diseño visual y de interacción de ShopIO. Si algo de la interfaz cambia, se cambia **primero aquí** y después en el código.

- Los tokens están implementados en [`apps/web/src/styles/global.css`](apps/web/src/styles/global.css) (bloque `@theme` de Tailwind v4). Los nombres de este documento y los del CSS son los mismos.
- Los componentes viven en `apps/web/src/views/components/`.
- El comportamiento funcional (qué hace cada pantalla) está en [`specs/`](specs/README.md). Este documento define solo **cómo se ve y cómo se usa**.

> **Estado:** propuesta inicial. Los colores de marca y la tipografía están pendientes de decidir (ver [Decisiones abiertas](#decisiones-abiertas)).

---

## 1. Principios

1. **Claridad antes que decoración.** El producto y el precio son lo importante; la interfaz no compite con ellos.
2. **Coherencia por tokens.** Ningún componente usa colores de la paleta (`bg-indigo-600`); todos usan tokens semánticos (`bg-primary`). Cambiar la marca debe ser tocar un solo archivo.
3. **Accesible por defecto.** Cumplimos WCAG 2.2 AA desde el primer componente, no como una tarea posterior.
4. **Mobile first.** Se diseña primero para 360 px y se amplía hacia arriba.

## 2. Color

Siempre se usa el **token**, nunca el valor.

### Marca
| Token | Valor actual | Uso |
|---|---|---|
| `primary` | indigo-600 | Acción principal, enlaces, foco |
| `primary-hover` | indigo-700 | Hover/pressed de la acción principal |
| `primary-soft` | indigo-50 | Fondos de selección, destacados suaves |
| `on-primary` | white | Texto sobre `primary` |

### Superficies y texto
| Token | Valor actual | Uso |
|---|---|---|
| `surface` | white | Fondo de página y tarjetas |
| `surface-muted` | slate-50 | Secciones alternas, fondos de inputs deshabilitados |
| `border` | slate-200 | Bordes y separadores |
| `fg` | slate-900 | Texto principal |
| `fg-muted` | slate-600 | Texto secundario, ayudas, metadatos |

### Estados
Siempre en pareja: fondo `*-soft` con texto del color base.

| Estado | Texto | Fondo | Uso |
|---|---|---|---|
| Éxito | `success` (emerald-800) | `success-soft` (emerald-100) | Operación correcta, en stock |
| Aviso | `warning` (amber-800) | `warning-soft` (amber-100) | Pocas unidades, acción requerida |
| Error | `danger` (red-800) | `danger-soft` (red-100) | Errores, sin stock, acciones destructivas |
| Neutro | `neutral` (slate-600) | `neutral-soft` (slate-100) | Cargando, información sin carga emocional |

El color nunca es el único indicador: cada estado lleva también un texto (o un icono con etiqueta accesible).

## 3. Tipografía

- **Familia:** `font-sans` → pila del sistema (provisional).
- **Escala** (utilidades de Tailwind):

| Rol | Clase | Uso |
|---|---|---|
| Display | `text-4xl font-bold tracking-tight` | Título de la página de inicio |
| H1 | `text-3xl font-bold tracking-tight` | Título de página |
| H2 | `text-2xl font-semibold` | Secciones |
| H3 | `text-lg font-semibold` | Tarjetas, subsecciones |
| Cuerpo | `text-base` | Texto general |
| Pequeño | `text-sm` | Metadatos, badges, ayudas |

- Solo hay un `h1` por página y no se saltan niveles de encabezado.
- Precios: `font-semibold tabular-nums`.

## 4. Espaciado, forma y layout

- **Espaciado:** escala de Tailwind (múltiplos de 4 px). Valores preferidos: `gap-2`, `gap-4`, `p-4`, `p-8`, `gap-8`.
- **Radios:** `rounded-md` en inputs y botones, `rounded-lg` en tarjetas y `rounded-full` en badges y avatares.
- **Sombras:** solo `shadow-sm` (tarjetas) y `shadow-lg` (menús, modales).
- **Contenedores:** `max-w-3xl` para contenido de lectura y `max-w-7xl` para listados y catálogo. Siempre `mx-auto` y padding horizontal `px-4 sm:px-8`.
- **Breakpoints:** los de Tailwind (`sm` 640, `md` 768, `lg` 1024, `xl` 1280).

## 5. Componentes

Cada componente aparece aquí con su ruta, sus variantes y sus reglas. Un componente nuevo se documenta en la misma PR en que se crea.

### Badge de estado
`views/components/HealthBadge.tsx` (por ahora específico del estado de la API; se generalizará a `Badge` cuando haya un segundo uso).

- **Forma:** `inline-flex rounded-full px-3 py-1 text-sm font-medium`.
- **Variantes:** neutro (cargando), éxito y error, con los pares de color de la sección 2.
- **Accesibilidad:** `role="status"`, para que los lectores de pantalla anuncien los cambios.
- **Texto:** frase corta y sin punto final. Ejemplos: "API operativa · v0.1.0", "API no disponible", "Comprobando API…".

### Pendientes de diseñar
Button (primario, secundario, destructivo, enlace), Input y Field, ProductCard, Header y navegación, Footer, Modal y Toast. Se documentan aquí cuando los necesite una spec.

## 6. Interacción y accesibilidad

- **Foco visible siempre:** `focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary`. Nunca `outline-none` sin alternativa.
- **Contraste:** mínimo 4.5:1 en texto normal y 3:1 en texto grande y en elementos de interfaz. Las parejas de la sección 2 ya lo cumplen.
- **Áreas táctiles:** mínimo 44×44 px en móvil.
- **Estados de carga:** se usa texto o *skeleton*, nunca una pantalla vacía. Los errores se muestran donde ocurren, con un mensaje que diga qué hacer.
- **Movimiento:** transiciones de 150–200 ms y se respeta `motion-reduce:`.
- **Interactividad:** las páginas son HTML estático de Astro y solo se hidratan las islas que lo necesitan (`client:load` si se ve al cargar, `client:visible` si está más abajo).

## 7. Tono y textos

- Idioma: español, tuteando al usuario.
- Directo y breve. Los botones empiezan por un verbo ("Añadir al carrito", no "Carrito").
- Los mensajes de error dicen qué pasó y qué hacer, sin códigos técnicos.

## Decisiones abiertas

| Tema | Opciones | Estado |
|---|---|---|
| Color de marca | indigo provisional | Pendiente |
| Tipografía | Sistema / Inter / otra | Pendiente |
| Modo oscuro | Sí (tokens ya preparados) / No | Pendiente |
| Iconos | Lucide / Heroicons | Pendiente |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial: tokens de color y tipografía, Badge de estado |
