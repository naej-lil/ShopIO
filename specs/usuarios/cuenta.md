# Usuarios · Cuenta y sesión

| | |
|---|---|
| **Estado** | Implementada |
| **Última actualización** | 2026-12-21 |
| **Relacionadas** | `usuarios/perfil-y-preferencias` |

## Resumen
Registro e inicio de sesión con email y contraseña. La autenticación es propia, en Rust, con tokens *bearer* válidos tanto para la web como para la futura app nativa.

## Criterios de aceptación
- **CA1** — `POST /api/auth/register {name, email, password}` crea la cuenta y devuelve `SessionView` (`access_token`, `refresh_token`, `user`). El email se guarda en minúsculas y sin espacios.
- **CA2** — Contraseña de 8 caracteres como mínimo; email con formato válido; nombre de 1 a 60 caracteres. Si no se cumple: `422 validation` con un mensaje en español.
- **CA3** — Un email ya registrado devuelve `409 conflict` ("Ya existe una cuenta con ese email").
- **CA4** — `POST /api/auth/login {email, password}` devuelve `SessionView`. Unas credenciales incorrectas devuelven `401 unauthorized` con el mismo mensaje tanto si el email existe como si no.
- **CA5** — Las contraseñas se guardan con hash **Argon2id**; nunca en claro.
- **CA6** — El `access_token` dura 15 minutos. El `refresh_token` dura 30 días, se guarda hasheado (SHA-256) y es **de un solo uso**: `POST /api/auth/refresh` lo invalida y devuelve un par nuevo. Reutilizar un token ya usado devuelve `401`.
- **CA7** — `POST /api/auth/logout {refresh_token}` invalida ese token.
- **CA8** — Las rutas protegidas sin token, o con un token caducado o inválido, devuelven `401 unauthorized`.
- **CA9** — La web guarda la sesión en `localStorage`, renueva el `access_token` automáticamente cuando recibe un 401 y muestra "Entrar" / "Crear cuenta" o el nombre del usuario.

## Diseño técnico
- **Datos (`migrations/0003_usuarios.sql`):** `users(id uuid, email unique, name, password_hash, created_at)` y `refresh_tokens(id, user_id, token_hash, expires_at, used_at)`.
- **Tokens de acceso:** JWT HS256 (`jsonwebtoken`) con `sub = user_id` y `exp`. El secreto está en `JWT_SECRET` (obligatorio en producción, ≥ 32 caracteres).
- **Model:** `models::user`, `models::auth` (hash, verificación y emisión de tokens).
- **Controller:** `auth_controller`. Extractor `AuthUser` para rutas protegidas.
- **Frontend:** `models/auth.ts`, `controllers/useSession.ts`, páginas `/entrar` y `/registro`.

## Trazabilidad
| Criterio | Test |
|---|---|
| CA1–CA8 | `apps/api/tests/auth.rs` |
| CA5 | `models::auth::tests` |
| CA9 | `models/auth.test.ts` |

## Historial
| Fecha | Cambio |
|---|---|
| 2026-12-21 | Versión inicial |
