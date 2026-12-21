# 001 — Health check

**Estado:** Implementada
**Rama:** feat/001-health-check

## Contexto
Los pipelines de CI/CD, el balanceador y el frontend necesitan comprobar que la API está viva y qué versión se ha desplegado.

## Historias de usuario
- Como operador, quiero consultar un endpoint de salud para saber si la API está en marcha.
- Como usuario de la tienda, quiero ver si el servicio está disponible.

## Criterios de aceptación
- **CA1** — Given la API arrancada, When hago `GET /api/health`, Then recibo `200` con `{ "status": "ok", "version": "<versión del crate>" }`.
- **CA2** — Given una ruta inexistente bajo `/api`, When la pido, Then recibo `404` con `{ "error": "not_found", "message": … }`.
- **CA3** — Given la API responde, When el frontend carga, Then muestra "API operativa" y la versión.
- **CA4** — Given la API no responde, When el frontend carga, Then muestra "API no disponible".

## Fuera de alcance
- Comprobar la conexión con la base de datos (spec posterior).
