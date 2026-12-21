//! Spec recetas/recetario.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use ts_rs::TS;

use crate::{
    error::AppResult,
    models::catalog::{Animal, Catalog},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Meal {
    Desayuno,
    Comida,
    Merienda,
    Cena,
}

impl Meal {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "desayuno" => Some(Self::Desayuno),
            "comida" => Some(Self::Comida),
            "merienda" => Some(Self::Merienda),
            "cena" => Some(Self::Cena),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Desayuno => "desayuno",
            Self::Comida => "comida",
            Self::Merienda => "merienda",
            Self::Cena => "cena",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Diet {
    Vegetariana,
    Vegana,
    SinGluten,
}

impl Diet {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "vegetariana" => Some(Self::Vegetariana),
            "vegana" => Some(Self::Vegana),
            "sin_gluten" => Some(Self::SinGluten),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Ingredient {
    pub product_id: String,
    pub quantity: f64,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub servings: i32,
    pub minutes: i32,
    pub difficulty: String,
    pub meals: Vec<Meal>,
    pub steps: Vec<String>,
    pub source: String,
    pub author: String,
    pub license: String,
    pub source_url: Option<String>,
    pub ingredients: Vec<Ingredient>,
}

/// Restricciones alimentarias de un usuario o de una petición de plan.
#[derive(Debug, Clone, Default)]
pub struct Restrictions {
    pub diets: Vec<Diet>,
    pub allergens: Vec<String>,
    pub excluded_products: Vec<String>,
}

impl Recipe {
    /// CA3: dietas que cumple la receta, deducidas de sus ingredientes.
    #[must_use]
    pub fn diets(&self, catalog: &Catalog) -> Vec<Diet> {
        let products: Vec<_> = self
            .ingredients
            .iter()
            .filter_map(|i| catalog.product(&i.product_id))
            .collect();
        let mut diets = Vec::new();
        if products
            .iter()
            .all(|p| matches!(p.animal, Animal::None | Animal::DairyEgg))
        {
            diets.push(Diet::Vegetariana);
        }
        if products.iter().all(|p| p.animal == Animal::None) {
            diets.push(Diet::Vegana);
        }
        if !products
            .iter()
            .any(|p| p.allergens.iter().any(|a| a == "gluten"))
        {
            diets.push(Diet::SinGluten);
        }
        diets
    }

    /// CA4: unión de los alérgenos de sus ingredientes.
    #[must_use]
    pub fn allergens(&self, catalog: &Catalog) -> BTreeSet<String> {
        self.ingredients
            .iter()
            .filter_map(|i| catalog.product(&i.product_id))
            .flat_map(|p| p.allergens.iter().cloned())
            .collect()
    }

    /// Filtro duro del planificador (spec planificador/plan-semanal CA2).
    #[must_use]
    pub fn complies(&self, catalog: &Catalog, restrictions: &Restrictions) -> bool {
        let diets = self.diets(catalog);
        let allergens = self.allergens(catalog);
        restrictions.diets.iter().all(|d| diets.contains(d))
            && !restrictions.allergens.iter().any(|a| allergens.contains(a))
            && !self
                .ingredients
                .iter()
                .any(|i| restrictions.excluded_products.contains(&i.product_id))
    }

    /// Ingredientes escalados a `people` raciones.
    #[must_use]
    pub fn scaled(&self, people: u32) -> Vec<(&Ingredient, f64)> {
        let factor = f64::from(people) / f64::from(self.servings.max(1));
        self.ingredients
            .iter()
            .map(|i| (i, i.quantity * factor))
            .collect()
    }

    /// Coste proporcional (precio por kg/L/ud × cantidad) de los ingredientes no básicos,
    /// en la cadena más barata por precio unitario. Orientativo para la ficha de la receta.
    #[must_use]
    pub fn estimated_cost_cents(&self, catalog: &Catalog, people: u32) -> i64 {
        self.scaled(people)
            .into_iter()
            .filter(|(i, _)| catalog.product(&i.product_id).is_some_and(|p| !p.pantry))
            .filter_map(|(i, qty)| {
                catalog
                    .offers_of(&i.product_id)
                    .iter()
                    .map(super::catalog::Offer::unit_price_cents)
                    .min()
                    .map(|unit| {
                        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
                        let cost = (unit as f64 * qty).round() as i64;
                        cost
                    })
            })
            .sum()
    }
}

#[derive(FromRow)]
struct RecipeRow {
    id: String,
    name: String,
    icon: String,
    description: String,
    servings: i32,
    minutes: i32,
    difficulty: String,
    meals: Vec<String>,
    steps: Vec<String>,
    source: String,
    author: String,
    license: String,
    source_url: Option<String>,
}

/// Carga todas las recetas con sus ingredientes, ordenadas por nombre.
///
/// # Errors
/// Error de base de datos.
pub async fn load_all(db: &PgPool) -> AppResult<Vec<Recipe>> {
    let rows = sqlx::query_as::<_, RecipeRow>(
        "SELECT id, name, icon, description, servings, minutes, difficulty, meals, steps,
                source, author, license, source_url
         FROM recipes ORDER BY name",
    )
    .fetch_all(db)
    .await?;

    let mut ingredients: HashMap<String, Vec<Ingredient>> = HashMap::new();
    for (recipe_id, product_id, quantity, note) in sqlx::query_as::<_, (String, String, f64, Option<String>)>(
        "SELECT recipe_id, product_id, quantity, note FROM recipe_ingredients ORDER BY recipe_id, position",
    )
    .fetch_all(db)
    .await?
    {
        ingredients.entry(recipe_id).or_default().push(Ingredient {
            product_id,
            quantity,
            note,
        });
    }

    Ok(rows
        .into_iter()
        .map(|r| Recipe {
            ingredients: ingredients.remove(&r.id).unwrap_or_default(),
            id: r.id,
            name: r.name,
            icon: r.icon,
            description: r.description,
            servings: r.servings,
            minutes: r.minutes,
            difficulty: r.difficulty,
            meals: r.meals.iter().filter_map(|m| Meal::parse(m)).collect(),
            steps: r.steps,
            source: r.source,
            author: r.author,
            license: r.license,
            source_url: r.source_url,
        })
        .collect())
}

#[cfg(test)]
pub mod fixtures {
    #![allow(clippy::must_use_candidate)]
    use super::*;

    pub fn recipe(id: &str, meals: &[Meal], servings: i32, ingredients: &[(&str, f64)]) -> Recipe {
        Recipe {
            id: id.into(),
            name: id.into(),
            icon: "cooking-pot".into(),
            description: String::new(),
            servings,
            minutes: 20,
            difficulty: "facil".into(),
            meals: meals.to_vec(),
            steps: vec![],
            source: "ShopIO".into(),
            author: "ShopIO".into(),
            license: "CC BY 4.0".into(),
            source_url: None,
            ingredients: ingredients
                .iter()
                .map(|(p, q)| Ingredient {
                    product_id: (*p).into(),
                    quantity: *q,
                    note: None,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::recipe;
    use super::*;
    use crate::models::catalog::{Unit, fixtures::*};

    fn cat() -> Catalog {
        catalog(
            vec![
                product("arroz", Unit::Kg, Animal::None, false, &[]),
                product("huevos", Unit::Ud, Animal::DairyEgg, false, &["huevo"]),
                product("pollo", Unit::Kg, Animal::Meat, false, &[]),
                product("pasta", Unit::Kg, Animal::None, false, &["gluten"]),
                product("sal", Unit::Kg, Animal::None, true, &[]),
            ],
            vec![
                offer("mercadona", "arroz", 1.0, 135),
                offer("dia", "arroz", 1.0, 120),
                offer("mercadona", "huevos", 12.0, 240),
                offer("mercadona", "sal", 1.0, 35),
            ],
        )
    }

    #[test]
    fn diets_are_derived_from_ingredients() {
        // CA3
        let c = cat();
        let veg = recipe("r", &[Meal::Comida], 4, &[("arroz", 0.3), ("sal", 0.01)]);
        assert_eq!(
            veg.diets(&c),
            [Diet::Vegetariana, Diet::Vegana, Diet::SinGluten]
        );
        let egg = recipe("r", &[Meal::Comida], 4, &[("arroz", 0.3), ("huevos", 4.0)]);
        assert_eq!(egg.diets(&c), [Diet::Vegetariana, Diet::SinGluten]);
        let meat = recipe("r", &[Meal::Comida], 4, &[("pasta", 0.3), ("pollo", 0.5)]);
        assert_eq!(meat.diets(&c), Vec::<Diet>::new());
    }

    #[test]
    fn allergens_are_union_of_ingredients() {
        // CA4
        let c = cat();
        let r = recipe("r", &[Meal::Comida], 4, &[("pasta", 0.3), ("huevos", 2.0)]);
        assert_eq!(
            r.allergens(&c).into_iter().collect::<Vec<_>>(),
            ["gluten", "huevo"]
        );
    }

    #[test]
    fn complies_applies_all_restrictions() {
        let c = cat();
        let r = recipe("r", &[Meal::Comida], 4, &[("arroz", 0.3), ("huevos", 2.0)]);
        assert!(r.complies(&c, &Restrictions::default()));
        let vegana = Restrictions {
            diets: vec![Diet::Vegana],
            ..Default::default()
        };
        assert!(!r.complies(&c, &vegana));
        let alergia = Restrictions {
            allergens: vec!["huevo".into()],
            ..Default::default()
        };
        assert!(!r.complies(&c, &alergia));
        let excluido = Restrictions {
            excluded_products: vec!["arroz".into()],
            ..Default::default()
        };
        assert!(!r.complies(&c, &excluido));
    }

    #[test]
    fn scales_and_estimates_cost_without_pantry() {
        let c = cat();
        let r = recipe("r", &[Meal::Comida], 4, &[("arroz", 0.4), ("sal", 0.01)]);
        let scaled: Vec<f64> = r.scaled(2).iter().map(|(_, q)| *q).collect();
        assert_eq!(scaled, [0.2, 0.005]);
        // 0,2 kg × 1,20 €/kg (Dia) = 24 céntimos; la sal no cuenta
        assert_eq!(r.estimated_cost_cents(&c, 2), 24);
    }
}
