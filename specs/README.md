# Specs (Spec-Driven Development)

Toda funcionalidad empieza aquí, **antes** de escribir código.

## Flujo

1. Crear `specs/NNN-nombre-corto/` copiando `specs/_template/`.
2. `spec.md` — QUÉ y POR QUÉ: historias de usuario y criterios de aceptación (Given/When/Then). Sin detalles de implementación.
3. `plan.md` — CÓMO: capas MVC afectadas, contrato HTTP, cambios de BD/migraciones, tipos compartidos.
4. `tasks.md` — tareas pequeñas y ordenadas. Cada una empieza por un test que falla (TDD: rojo → verde → refactor).
5. La spec se revisa en la PR junto al código. Si la implementación cambia el contrato, se actualiza la spec en la misma PR.

## Convenciones

- Numeración secuencial de 3 dígitos (`001`, `002`…). La rama se llama `feat/NNN-nombre-corto`.
- Cada criterio de aceptación debe poder rastrearse hasta al menos un test.
- Estado en la cabecera de `spec.md`: `Borrador` → `Aprobada` → `Implementada`.
