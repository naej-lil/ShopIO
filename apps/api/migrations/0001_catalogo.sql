-- Spec catalogo/productos-y-precios
CREATE TABLE stores (
    id       TEXT PRIMARY KEY,
    name     TEXT NOT NULL,
    color    TEXT NOT NULL,
    position INT  NOT NULL
);

CREATE TABLE categories (
    id       TEXT PRIMARY KEY,
    name     TEXT NOT NULL,
    icon     TEXT NOT NULL,
    position INT  NOT NULL
);

CREATE TABLE allergens (
    id   TEXT PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE products (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    icon        TEXT NOT NULL,
    category_id TEXT NOT NULL REFERENCES categories (id),
    unit        TEXT NOT NULL CHECK (unit IN ('kg', 'l', 'ud')),
    animal      TEXT NOT NULL DEFAULT 'none' CHECK (animal IN ('none', 'dairy_egg', 'meat', 'fish')),
    pantry      BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE product_allergens (
    product_id  TEXT NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    allergen_id TEXT NOT NULL REFERENCES allergens (id),
    PRIMARY KEY (product_id, allergen_id)
);

CREATE TABLE offers (
    id           BIGSERIAL PRIMARY KEY,
    store_id     TEXT NOT NULL REFERENCES stores (id),
    product_id   TEXT NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    item_name    TEXT NOT NULL,
    package_size DOUBLE PRECISION NOT NULL CHECK (package_size > 0),
    price_cents  INT NOT NULL CHECK (price_cents > 0),
    zone         TEXT NOT NULL DEFAULT 'ES',
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (store_id, product_id, zone)
);
CREATE INDEX offers_product_idx ON offers (product_id);

CREATE TABLE catalog_meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
