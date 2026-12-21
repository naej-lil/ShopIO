use serde::Serialize;
use ts_rs::TS;

use crate::models::{
    catalog::{Catalog, Unit},
    recipe::{Diet, Meal, Recipe},
};

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct RecipeSummaryView {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub servings: i32,
    pub minutes: i32,
    pub difficulty: String,
    pub meals: Vec<Meal>,
    pub diets: Vec<Diet>,
    pub allergens: Vec<String>,
}

impl RecipeSummaryView {
    #[must_use]
    pub fn build(recipe: &Recipe, catalog: &Catalog) -> Self {
        Self {
            id: recipe.id.clone(),
            name: recipe.name.clone(),
            icon: recipe.icon.clone(),
            description: recipe.description.clone(),
            servings: recipe.servings,
            minutes: recipe.minutes,
            difficulty: recipe.difficulty.clone(),
            meals: recipe.meals.clone(),
            diets: recipe.diets(catalog),
            allergens: recipe.allergens(catalog).into_iter().collect(),
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct RecipeIngredientView {
    pub product_id: String,
    pub name: String,
    pub icon: String,
    pub quantity: f64,
    pub unit: Unit,
    pub note: Option<String>,
    pub pantry: bool,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct RecipeDetailView {
    #[serde(flatten)]
    #[ts(flatten)]
    pub summary: RecipeSummaryView,
    pub people: u32,
    pub ingredients: Vec<RecipeIngredientView>,
    pub steps: Vec<String>,
    pub estimated_cost_cents: i32,
    pub source: String,
    pub author: String,
    pub license: String,
    pub source_url: Option<String>,
}

impl RecipeDetailView {
    #[must_use]
    pub fn build(recipe: &Recipe, catalog: &Catalog, people: u32) -> Self {
        Self {
            summary: RecipeSummaryView::build(recipe, catalog),
            people,
            ingredients: recipe
                .scaled(people)
                .into_iter()
                .filter_map(|(i, quantity)| {
                    let p = catalog.product(&i.product_id)?;
                    Some(RecipeIngredientView {
                        product_id: p.id.clone(),
                        name: p.name.clone(),
                        icon: p.icon.clone(),
                        quantity: (quantity * 1000.0).round() / 1000.0,
                        unit: p.unit,
                        note: i.note.clone(),
                        pantry: p.pantry,
                    })
                })
                .collect(),
            steps: recipe.steps.clone(),
            estimated_cost_cents: i32::try_from(recipe.estimated_cost_cents(catalog, people))
                .unwrap_or(i32::MAX),
            source: recipe.source.clone(),
            author: recipe.author.clone(),
            license: recipe.license.clone(),
            source_url: recipe.source_url.clone(),
        }
    }
}
