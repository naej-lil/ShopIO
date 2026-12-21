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
- comidas que se planifican cada día, elegidas por el usuario entre desayuno, comida, merienda y cena (por defecto, comida y cena);
- preferencias y restricciones (ver 4.5);
- supermercado: **todos** (por defecto) o **uno solo** elegido por el usuario.

**Salida:**
- un menú por días con sus recetas;
- la lista de la compra con cantidades ajustadas al número de personas;
- dónde comprar cada cosa:
  - **modo varios supermercados** (por defecto): cada producto en la cadena donde sea más barato, para maximizar el ahorro;
  - **modo un solo supermercado**: toda la compra en la cadena que elija el usuario, para hacer un único viaje;
  - en ambos modos se muestra cuánto costaría la misma compra en las demás cadenas, para que el usuario vea la diferencia;
- el coste total y por persona y día, y el ahorro frente a otras opciones.

### 4.3 Recetas
- Recetas que se pueden hacer con la compra propuesta, con raciones escaladas al número de personas.
- Aprovechar ingredientes entre recetas para no desperdiciar comida (por ejemplo, el pollo del lunes se reutiliza en la ensalada del martes).
- **Las recetas están en la base de datos propia (Postgres)**, con ingredientes estructurados (producto genérico, cantidad, unidad), raciones, tiempo, dificultad y etiquetas de dieta y alérgenos. El planificador solo elige entre recetas de la base de datos; no se inventan recetas al vuelo.
- **Origen de las recetas:** solo se importan de fuentes con **licencia compatible** con el uso del proyecto (dominio público, CC0, CC BY, CC BY-SA). Cada receta guarda su fuente, su autor, su licencia y la URL original. La app muestra la atribución cuando la licencia la exige, y las recetas derivadas de CC BY-SA mantienen esa licencia. No se importan recetas de webs sin licencia explícita.

### 4.4 Cuentas de usuario
Hay cuentas desde el MVP, para que la experiencia sea personalizada.
- Registro e inicio de sesión.
- El perfil guarda el tamaño del hogar, el código postal, el supermercado preferido y las preferencias de 4.5, de modo que el planificador ya viene relleno.
- Se pueden guardar planes y listas de la compra y repetirlos.
- **Ubicación:** los precios y el surtido se consultan según el **código postal** del usuario, porque algunas cadenas (Mercadona, por ejemplo) varían por zona. Sin código postal (antes de registrarse o si no lo indica) se usa una zona por defecto y se avisa de que los precios son orientativos.
- **Autenticación propia en Rust:** contraseñas con hash Argon2id y tokens *bearer* (de acceso de vida corta y de refresco rotatorio). Se usan tokens en lugar de solo cookies para que la futura app nativa use el mismo sistema que la web.

### 4.5 Preferencias y restricciones alimentarias
- **Dietas:** vegetariana, vegana, sin gluten y otras que se definan.
- **Alérgenos:** los 14 de declaración obligatoria en la UE (Reglamento 1169/2011): gluten, crustáceos, huevo, pescado, cacahuete, soja, leche, frutos de cáscara, apio, mostaza, sésamo, sulfitos, altramuces y moluscos.
- **Ingredientes excluidos:** los que el usuario no quiere.
- Son **filtros duros**: una receta que incumpla una restricción nunca se propone.
- Los alérgenos de una receta se calculan a partir de sus ingredientes, no se escriben a mano. La app muestra un aviso de que el usuario debe revisar siempre el etiquetado del producto.

### 4.6 Plataformas
- **Ahora:** solo web, adaptable a móvil (mobile first, ver `DESIGN.md`).
- **Futuro:** app nativa. Esto condiciona la arquitectura desde hoy:
  - toda la lógica de negocio (planificador, comparador, recetas) vive en la **API de Rust**; el frontend solo presenta los datos;
  - la API es un contrato estable y versionado (`/api/...` con tipos generados), utilizable por cualquier cliente;
  - la autenticación usa tokens, no depende solo de cookies del navegador.

## 5. Flujo principal

1. El usuario introduce el presupuesto, las personas, los días y sus preferencias.
2. ShopIO busca los productos candidatos y sus precios actuales en los supermercados.
3. Elige recetas que encajan con las preferencias y caben en el presupuesto.
4. Calcula las cantidades, agrupa los ingredientes y elige el supermercado más conveniente.
5. Muestra el menú, la lista de la compra y el coste.
6. El usuario cambia una receta o un producto y el plan se recalcula.

## 6. Datos: precios de supermercados

Es la pieza más delicada del proyecto.

- **Cadenas del MVP:** **Mercadona, Carrefour y Dia**. Se añadirán otras más adelante.
- **Fuentes:** las webs y APIs públicas de compra online de cada cadena. No suelen existir APIs oficiales, así que lo más probable es tener que extraer los datos de sus webs. Cada cadena es un adaptador independiente en el backend, de modo que añadir una cadena nueva no toca el resto.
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

### Decididas
| Pregunta | Decisión | Fecha |
|---|---|---|
| ¿Qué cadenas entran en el MVP? | Mercadona, Carrefour y Dia | 2026-12-21 |
| ¿De dónde salen las recetas? | Base de datos propia | 2026-12-21 |
| ¿Uno o varios supermercados? | Varios por defecto, con opción de elegir uno solo | 2026-12-21 |
| ¿Cuentas de usuario en el MVP? | Sí, para personalizar la experiencia | 2026-12-21 |
| ¿Preferencias y restricciones? | Sí: dietas, 14 alérgenos UE e ingredientes excluidos | 2026-12-21 |
| ¿Cómo se llena la base de datos de recetas? | Solo fuentes con licencia compatible, guardando la atribución | 2026-12-21 |
| ¿Sistema de autenticación? | Propio en Rust (Argon2id + tokens bearer) | 2026-12-21 |
| ¿Se tiene en cuenta la ubicación? | Sí, por código postal | 2026-12-21 |
| ¿Comidas por día configurables? | Sí, el usuario elige cuáles | 2026-12-21 |
| ¿Plataformas? | Web ahora; app nativa en el futuro | 2026-12-21 |

### Pendientes
| Pregunta | Opciones |
|---|---|
| ¿Términos de uso de las cadenas? | Revisarlos por cadena antes de implementar cada adaptador |
| ¿Qué datasets de recetas concretos? | Elegirlos en la spec `recetas/importacion` verificando su licencia |
| ¿Tecnología de la app nativa? | Decidir cuando llegue (React Native, Tauri Mobile, nativa…) |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial a partir de la descripción del proyecto |
| 2026-12-21 | Decisiones del MVP: cadenas, recetas en BD, modo un solo supermercado, cuentas y preferencias |
| 2026-12-21 | Licencias de recetas, autenticación propia, código postal, comidas elegibles y plataformas |
