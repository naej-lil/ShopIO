# CONTEXT.md — Contexto del proyecto ShopIO

Qué es ShopIO, para quién es y qué problema resuelve. Es el punto de partida para cualquier persona (o agente) que llegue al proyecto.

- **Comportamiento detallado:** [`specs/`](specs/README.md)
- **Diseño visual:** [`DESIGN.md`](DESIGN.md)
- **Arquitectura y comandos:** [`CLAUDE.md`](CLAUDE.md) y [`README.md`](README.md)

> Las partes marcadas como **[por confirmar]** son hipótesis que hay que validar antes de escribir su spec.

---

## 1. Visión

ShopIO ayuda a hacer la compra de supermercado en España **gastando lo justo y sabiendo qué cocinar**. El usuario indica cuánto quiere gastar, para cuántas personas y para cuántos días. ShopIO compara los precios de los supermercados y propone **qué comprar, dónde comprarlo y qué recetas preparar** con esa compra.

## 2. Problema

- Los precios de un mismo producto varían bastante entre cadenas (Mercadona, Carrefour, Dia, Lidl, Alcampo…), y compararlos a mano lleva mucho tiempo.
- Planificar las comidas de la semana con un presupuesto cerrado es tedioso: hay que decidir el menú, calcular cantidades y cuadrar el precio.
- Se compra de más o se tira comida porque la compra no está pensada en función de lo que se va a cocinar.

## 3. Usuarios objetivo

- **Hogares con presupuesto ajustado**, que quieren saber el mínimo que necesitan gastar para comer bien.
- **Personas que planifican la semana** (familias, compañeros de piso) y quieren un menú con su lista de la compra.
- **Usuarios que comparan precios**: buscan un producto concreto y quieren saber dónde está más barato.

## 4. Funcionalidades

### 4.1 Comparador de precios
- Buscar un producto y ver su precio en cada supermercado, ordenado de más barato a más caro.
- Comparar por **precio unitario** (€/kg, €/L, €/unidad), no solo por precio de envase.
- Filtrar por rango de precio, supermercado y categoría.

### 4.2 Planificador de compra y menú (funcionalidad principal)
**Entrada:**
- rango o tope de presupuesto (por ejemplo, 40–60 €);
- número de personas;
- número de días;
- comidas por día (comida, cena…) **[por confirmar]**;
- preferencias y restricciones: vegetariano, sin gluten, alergias, ingredientes que no gustan **[por confirmar]**.

**Salida:**
- un menú por días con sus recetas;
- la lista de la compra con cantidades ajustadas al número de personas;
- dónde comprar cada cosa: en un solo supermercado (el más barato en total) o repartiendo entre varios (el más barato por producto) **[por confirmar]**;
- el coste total y por persona y día, y el ahorro frente a otras opciones.

### 4.3 Recetas
- Recetas que se pueden hacer con la compra propuesta, con raciones escaladas al número de personas.
- Aprovechar ingredientes entre recetas para no desperdiciar comida (por ejemplo, el pollo del lunes se reutiliza en la ensalada del martes).
- Origen de las recetas **[por confirmar]**: base de datos propia, generadas con IA (Claude) o una combinación.

### 4.4 Usuarios **[por confirmar]**
- Guardar planes, listas y preferencias.
- Indicar el código postal, porque algunas cadenas (Mercadona, por ejemplo) tienen precios y surtido distintos según la zona.

## 5. Flujo principal

1. El usuario introduce el presupuesto, las personas, los días y sus preferencias.
2. ShopIO busca los productos candidatos y sus precios actuales en los supermercados.
3. Elige recetas que encajan con las preferencias y caben en el presupuesto.
4. Calcula las cantidades, agrupa los ingredientes y elige el supermercado más conveniente.
5. Muestra el menú, la lista de la compra y el coste.
6. El usuario cambia una receta o un producto y el plan se recalcula.

## 6. Datos: precios de supermercados

Es la pieza más delicada del proyecto.

- **Fuentes:** las webs y APIs públicas de compra online de cada cadena. No suelen existir APIs oficiales, así que lo más probable es tener que extraer los datos de sus webs **[por confirmar las cadenas]**.
- **Riesgos:**
  - Términos de uso: algunas cadenas prohíben la extracción automática de datos. Hay que revisarlos por cadena y respetar `robots.txt` y límites de peticiones.
  - Las webs cambian sin avisar, así que hace falta monitorizar cuándo deja de funcionar la extracción.
  - Los precios varían por código postal y cambian con frecuencia.
- **Normalización:** cada cadena nombra y empaqueta distinto ("Leche entera Hacendado 1L" frente a "Leche entera Carrefour brik 1 l"). Hay que **emparejar productos equivalentes** entre cadenas y calcular el precio unitario.
- **Actualización:** tareas programadas en el backend (Rust) que guardan los precios en Postgres con fecha, lo que permite además mostrar el histórico de precios.

## 7. Glosario

| Término | Significado |
|---|---|
| **Producto** | Artículo concreto de una cadena (marca, formato, precio) |
| **Producto genérico** | Concepto que agrupa productos equivalentes de varias cadenas ("leche entera 1 L") |
| **Ingrediente** | Lo que usa una receta. Se asocia a un producto genérico |
| **Precio unitario** | Precio normalizado por kg, L o unidad |
| **Plan** | Resultado del planificador: menú, lista de la compra y coste |
| **Cadena** | Supermercado (Mercadona, Carrefour…) |

## 8. Secciones de specs previstas

| Sección | Capacidades |
|---|---|
| `plataforma/` | Salud de la API, errores, configuración |
| `supermercados/` | Fuentes de datos por cadena y actualización de precios |
| `catalogo/` | Productos, productos genéricos, emparejamiento y búsqueda |
| `comparador/` | Comparación de precios y filtros |
| `recetas/` | Recetas, ingredientes y escalado de raciones |
| `planificador/` | Generación del plan con presupuesto, personas y días |
| `usuarios/` | Cuenta, preferencias, código postal y planes guardados |

## 9. Decisiones abiertas

| Pregunta | Opciones | Estado |
|---|---|---|
| ¿Qué cadenas entran en el MVP? | Mercadona, Carrefour, Dia, Lidl, Alcampo, Eroski, Consum… | Pendiente |
| ¿De dónde salen las recetas? | Base de datos propia / IA / mixto | Pendiente |
| ¿La compra se reparte entre varios supermercados? | Uno solo / varios / que lo elija el usuario | Pendiente |
| ¿Hacen falta cuentas de usuario en el MVP? | Sí / No (todo anónimo) | Pendiente |
| ¿Se tiene en cuenta la ubicación? | Código postal / precios nacionales | Pendiente |
| ¿Solo web, o también móvil? | Web responsive / PWA / app nativa | Pendiente |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial a partir de la descripción del proyecto |
