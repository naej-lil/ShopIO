-- Spec recetas/recetario
CREATE TABLE recipes (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    icon        TEXT NOT NULL,
    description TEXT NOT NULL,
    servings    INT  NOT NULL CHECK (servings > 0),
    minutes     INT  NOT NULL CHECK (minutes > 0),
    difficulty  TEXT NOT NULL CHECK (difficulty IN ('facil', 'media')),
    meals       TEXT[] NOT NULL,
    steps       TEXT[] NOT NULL,
    source      TEXT NOT NULL,
    author      TEXT NOT NULL,
    license     TEXT NOT NULL,
    source_url  TEXT
);

CREATE TABLE recipe_ingredients (
    recipe_id  TEXT NOT NULL REFERENCES recipes (id) ON DELETE CASCADE,
    product_id TEXT NOT NULL REFERENCES products (id),
    quantity   DOUBLE PRECISION NOT NULL CHECK (quantity > 0),
    note       TEXT,
    position   INT NOT NULL,
    PRIMARY KEY (recipe_id, product_id)
);
