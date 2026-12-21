# Specs de ShopIO

Las specs son la **documentación viva** del comportamiento de ShopIO. Cada archivo describe cómo funciona **hoy** una capacidad del producto. Están pensadas para que las lean tanto personas como Claude.

## Índice

| Sección | Spec | Qué cubre | Estado |
|---|---|---|---|
| Plataforma | [salud-api](plataforma/salud-api.md) | Endpoint de salud, formato de errores, indicador de estado en la web | Implementada |
| Plataforma | [despliegue](plataforma/despliegue.md) | Imagen Docker única, Coolify, migraciones al arrancar | Implementada |
| Catálogo | [productos-y-precios](catalogo/productos-y-precios.md) | Supermercados, categorías, productos genéricos, ofertas, datos de ejemplo | Implementada (datos de ejemplo) |
| Comparador | [busqueda](comparador/busqueda.md) | Buscar productos y comparar precios entre cadenas | Implementada |
| Recetas | [recetario](recetas/recetario.md) | Recetas con ingredientes, dietas y alérgenos calculados, licencias | Implementada |
| Planificador | [plan-semanal](planificador/plan-semanal.md) | Menú + lista de la compra por presupuesto, personas, días y comidas | Implementada |
| Usuarios | [cuenta](usuarios/cuenta.md) | Registro, login, tokens bearer con refresco | Implementada |
| Usuarios | [perfil-y-preferencias](usuarios/perfil-y-preferencias.md) | Perfil, preferencias y planes guardados | Implementada |

**Secciones previstas** (se crean cuando llegue su primera spec; detalle en [`CONTEXT.md`](../CONTEXT.md) §8): `supermercados/` (adaptadores por cadena y actualización de precios), `catalogo/` (productos, emparejamiento entre cadenas y búsqueda), `comparador/`, `recetas/` (recetas, importación con licencia, raciones), `planificador/` (plan por presupuesto, personas, días y comidas) y `usuarios/` (cuenta, autenticación, preferencias y código postal).

## Reglas

### 1. Leer antes de escribir
Antes de tocar código, lee la spec de la capacidad afectada y las de su sección. Si el cambio contradice algo que dice la spec, se resuelve **antes** de implementar: o se ajusta la spec o se descarta el cambio.

### 2. Editar antes que crear
Cada spec corresponde a una **capacidad**, no a una tarea. Ampliaciones, correcciones y ajustes se hacen **editando la spec existente**: se añaden o modifican criterios de aceptación y se anota el cambio en su *Historial*.

Solo se crea una spec nueva si se cumplen las tres condiciones:
- es una capacidad que un usuario u operador reconocería como algo distinto (por ejemplo, "carrito" frente a "catálogo");
- no encaja en ninguna spec existente sin desvirtuarla;
- va a tener sus propios criterios de aceptación, no uno o dos sueltos.

Si una spec crece demasiado (más de unos 15 criterios), se divide en dos dentro de la misma sección y se actualiza el índice.

### 3. Orden y nombres
- `specs/<sección>/<capacidad>.md`, en minúsculas, con guiones y en español. Ejemplo: `catalogo/busqueda.md`.
- Toda spec aparece en el índice de este archivo.
- Los criterios se numeran `CA1`, `CA2`… y **nunca se renumeran**. Si un criterio se elimina, se marca ~~tachado~~ con la fecha, para que los tests y commits antiguos sigan teniendo sentido.
- Para referirse a un criterio se usa `<sección>/<capacidad>#CAn`. Ejemplo: `plataforma/salud-api#CA3`.

### 4. Ciclo de cambio
1. Leer la spec (regla 1) y editarla o crearla. Estado: `En cambio`.
2. TDD: test en rojo → implementación → verde → refactor. Cada test lleva un comentario con el criterio que cubre.
3. Actualizar la tabla de trazabilidad y el *Historial*. Estado: `Implementada`.
4. La spec va en el mismo commit que el código.

Se trabaja directamente en `dev` (ver `CLAUDE.md`). En los commits se indica la spec: `feat(catalogo/busqueda): …`.

## Plantilla

Copia [`_plantilla.md`](_plantilla.md).
