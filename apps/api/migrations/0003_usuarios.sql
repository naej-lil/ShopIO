-- Specs usuarios/cuenta y usuarios/perfil-y-preferencias
CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email         TEXT NOT NULL UNIQUE,
    name          TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE refresh_tokens (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    used_at    TIMESTAMPTZ
);

CREATE TABLE profiles (
    user_id           UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    household_size    INT NOT NULL DEFAULT 2 CHECK (household_size BETWEEN 1 AND 12),
    postal_code       TEXT NOT NULL DEFAULT '',
    preferred_store   TEXT NOT NULL DEFAULT '',
    meals             TEXT[] NOT NULL DEFAULT ARRAY['comida', 'cena'],
    diets             TEXT[] NOT NULL DEFAULT '{}',
    allergens         TEXT[] NOT NULL DEFAULT '{}',
    excluded_products TEXT[] NOT NULL DEFAULT '{}'
);

CREATE TABLE saved_plans (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    request    JSONB NOT NULL,
    plan       JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX saved_plans_user_idx ON saved_plans (user_id, created_at DESC);
