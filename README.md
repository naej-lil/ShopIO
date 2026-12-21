# ShopIO

Compara precios de supermercados en España y crea planes de compra con recetas según presupuesto, personas y días. Contexto completo en [`CONTEXT.md`](CONTEXT.md).

Monorepo: frontend Astro + React + Tailwind (TypeScript) y API en Rust (Axum + SQLx + PostgreSQL), con arquitectura MVC en ambos lados.

## Requisitos

Node ≥ 22, pnpm 12, Rust stable, Docker.

## Puesta en marcha

```sh
cp .env.example .env
docker compose up -d db
pnpm install
pnpm dev:api   # http://localhost:8080/api/health
pnpm dev:web   # http://localhost:4321
```

## Flujo de trabajo

SDD + TDD: el comportamiento está documentado por secciones en [`specs/`](specs/README.md) y el diseño visual en [`DESIGN.md`](DESIGN.md). Cada cambio empieza leyendo y actualizando la spec relacionada, después tests en rojo y luego la implementación.

Ramas: `main` (producción) ← `dev` (integración) ← `feat/NNN-…`, `fix/…`. Siempre se trabaja desde `dev`, mediante PR y con el CI en verde.
