# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

ShopIO es una aplicación que compara precios de supermercados en España y genera planes de compra con recetas según presupuesto, personas y días. Lee `CONTEXT.md` para entender el producto, su glosario y las decisiones abiertas antes de diseñar cualquier funcionalidad.

Es un monorepo: `apps/web` (Astro + React + Tailwind v4, TypeScript) y `apps/api` (Rust, Axum + SQLx + PostgreSQL). Responde al usuario en español.

## Comandos

Desde la raíz:

```sh
docker compose up -d db        # Postgres local (credenciales en .env.example)
pnpm dev                       # BD + API (:8080) + web (:4321) a la vez, con recarga en caliente
pnpm dev:api                   # Solo la API (DATABASE_URL sale de .cargo/config.toml; con cargo-watch se recompila sola)
pnpm dev:web                   # Solo Astro (con --ignore-lock para que no se vaya a segundo plano)
pnpm test                      # Vitest + cargo test
pnpm lint                      # ESLint + Prettier + rustfmt + clippy (-D warnings)
pnpm types:gen                 # Regenera los tipos TS desde las vistas de Rust
```

Frontend (`cd apps/web`): `pnpm test`, `pnpm test:e2e` (Playwright, compila y sirve con `astro preview --ignore-lock`), `pnpm typecheck` (`astro check`), `pnpm format`.

Un solo test:

```sh
pnpm --filter web exec vitest run src/views/components/HealthBadge.test.tsx -t "CA3"
cargo test -p api --test health get_health_returns_ok_and_version
cargo test -p api models::health        # tests unitarios de un módulo
```

## Arquitectura MVC

Toda la lógica de negocio (planificador, comparador, recetas, alérgenos) vive en la API de Rust. El frontend web solo presenta los datos, porque en el futuro habrá una app nativa que consumirá la misma API. La autenticación usa tokens bearer, no solo cookies.

### Backend (`apps/api/src`)
- `models/`: dominio, reglas de negocio y acceso a datos con SQLx. Es la única capa que toca la BD.
- `views/`: structs `Serialize` que salen por HTTP. Todas derivan `ts_rs::TS` con `#[ts(export)]`. Nunca se serializa un modelo directamente: se usa `impl From<Model> for View`.
- `controllers/`: handlers de Axum finos. Extraen la entrada, llaman al modelo y devuelven `Json<View>` o `AppResult<…>`.
- `routes.rs`: único sitio donde se registran rutas (todo bajo `/api`). Las rutas desconocidas devuelven `AppError::NotFound`.
- `error.rs`: `AppError` → `ErrorView { error, message }` con su código HTTP. Los errores 5xx no filtran detalles.
- `state.rs`: `AppState` con el `PgPool` (`connect_lazy`, así que los tests sin BD usan `AppState::for_tests()`).
- Los tests de integración de `apps/api/tests/` llaman a `api::app(state)` con `tower::ServiceExt::oneshot`, sin abrir sockets.
- Migraciones en `apps/api/migrations/` (sqlx). El CI usa `SQLX_OFFLINE=true`: tras añadir consultas con `query!`, ejecuta `cargo sqlx prepare --workspace` y commitea `.sqlx/`.

### Contrato compartido Rust → TS
`.cargo/config.toml` fija `TS_RS_EXPORT_DIR`, de modo que `cargo test` escribe los tipos en `apps/web/src/models/generated/`. Esos archivos se generan y se commitean, pero no se editan a mano. El CI falla si quedan desactualizados.

### Frontend (`apps/web/src`)
- `models/`: tipos generados y acceso a la API. `models/api.ts` (`request<T>`, `ApiError`, `PUBLIC_API_URL`) es el único cliente HTTP.
- `controllers/`: hooks de React (`useX`) que llaman a los modelos y exponen un estado discriminado (`{ kind: … }`).
- `views/components/`: componentes React puros que reciben estado por props. `views/layouts/`: layouts Astro.
- `pages/`: rutas de Astro, que actúan como vistas de página. Montan islas (`client:load`) que conectan el controlador con la vista.
- ESLint prohíbe importar modelos desde `src/views/**`: las vistas siempre pasan por un controlador.

## Flujo de trabajo (obligatorio)

Las reglas completas están en `specs/README.md`. Lo esencial:

- **Lee antes de escribir**: antes de implementar o modificar cualquier cosa, lee en el índice de `specs/README.md` la spec relacionada y las de su sección. Si el cambio toca la interfaz, lee también `DESIGN.md`. Si la petición contradice una spec, señálalo al usuario antes de escribir código.
- **Edita antes que crear**: las specs son documentación viva por capacidad (`specs/<sección>/<capacidad>.md`), no por tarea. Una ampliación o corrección se hace editando la spec existente: añade criterios `CAn` (nunca renumeres; los eliminados se tachan) y una fila en *Historial*. Solo se crea una spec nueva para una capacidad realmente distinta, y en ese caso se añade al índice. Usa `specs/plataforma/salud-api.md` como ejemplo.
- **TDD**: escribe primero el test, comprueba que falla y solo después implementa. Cada test lleva un comentario `// Spec <sección>/<capacidad> — CAn`, y la tabla *Trazabilidad* de la spec enlaza cada criterio con sus tests.
- **Diseño**: `DESIGN.md` es la fuente de verdad visual. Los componentes usan solo los tokens semánticos de `apps/web/src/styles/global.css` (`bg-primary`, `text-fg-muted`, `bg-success-soft`…), nunca colores de la paleta. Un componente o token nuevo se documenta en `DESIGN.md` en el mismo commit.
- **Ramas y commits**: hay un único desarrollador y no se usan PRs. Se trabaja y se hace commit directamente en `dev`, que es la rama por defecto. Para un cambio grande se puede usar una rama local `feat/<sección>-<capacidad>` y fusionarla en `dev` en local. Cada commit lleva el código, sus tests y la spec actualizada juntos. Antes de hacer `git push` hay que pasar `pnpm lint` y `pnpm test` en local, y después comprobar el CI con `gh run list`. Para publicar, se hace fast-forward de `main` desde `dev` (`git switch main && git merge --ff-only dev && git push`), solo cuando el CI de `dev` esté en verde. GitHub impide el *force push* y el borrado de `main` y `dev`.
- El CI (`.github/workflows/ci.yml`) se ejecuta en cada push a `dev` y `main`, y debe estar en verde: fmt, clippy pedantic `-D warnings`, cargo test, sincronía de tipos, lint, typecheck, Vitest con coverage y Playwright.

## Particularidades

- TypeScript está fijado en `^6`: typescript-eslint y `astro check` todavía no soportan TS 7.
- Astro detecta agentes de IA y lanza `astro dev`/`preview` en segundo plano. Gestiónalo con `astro dev stop|status|logs`, o usa `--ignore-lock` para ejecutarlo en primer plano.
- Tailwind v4 se configura en CSS (`src/styles/global.css`), sin `tailwind.config`.
- `.env` contiene secretos: no lo leas ni lo modifiques. Documenta las variables nuevas en `.env.example`.
