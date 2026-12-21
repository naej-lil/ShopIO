use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::{
    catalog::{Catalog, Unit},
    planner::{BudgetStatus, Plan, PlanRequest, StoreMode},
    recipe::{Diet, Meal, Recipe},
};

/// Petición del planificador (spec planificador/plan-semanal, tabla de entrada).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanRequestView {
    pub budget_min_cents: i32,
    pub budget_max_cents: i32,
    pub people: u32,
    pub days: u32,
    pub meals: Vec<Meal>,
    pub diets: Vec<Diet>,
    pub allergens: Vec<String>,
    pub excluded_products: Vec<String>,
    pub store_mode: StoreMode,
    pub store: Option<String>,
}

impl From<&PlanRequestView> for PlanRequest {
    fn from(v: &PlanRequestView) -> Self {
        Self {
            budget_min_cents: i64::from(v.budget_min_cents),
            budget_max_cents: i64::from(v.budget_max_cents),
            people: v.people,
            days: v.days,
            meals: v.meals.clone(),
            diets: v.diets.clone(),
            allergens: v.allergens.clone(),
            excluded_products: v.excluded_products.clone(),
            store_mode: v.store_mode,
            store: v.store.clone().filter(|s| !s.is_empty()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlannedRecipeView {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub minutes: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlannedMealView {
    pub meal: Meal,
    pub recipe: PlannedRecipeView,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanDayView {
    pub day: u32,
    pub meals: Vec<PlannedMealView>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShoppingItemView {
    pub product_id: String,
    pub name: String,
    pub icon: String,
    pub unit: Unit,
    pub quantity: f64,
    pub store_id: String,
    pub item_name: String,
    pub package_size: f64,
    pub packages: u32,
    pub price_cents: i32,
    pub total_cents: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PantryItemView {
    pub product_id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StoreTotalView {
    pub store_id: String,
    pub total_cents: Option<i32>,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanView {
    pub request: PlanRequestView,
    pub days: Vec<PlanDayView>,
    pub items: Vec<ShoppingItemView>,
    pub pantry: Vec<PantryItemView>,
    pub total_cents: i32,
    pub per_person_day_cents: i32,
    pub budget_status: BudgetStatus,
    pub store_totals: Vec<StoreTotalView>,
    /// Ahorro frente a comprar todo en la cadena completa más cara.
    pub savings_cents: i32,
}

fn cents(value: i64) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

impl PlanView {
    #[must_use]
    pub fn build(
        plan: &Plan,
        request: &PlanRequestView,
        catalog: &Catalog,
        recipes: &[Recipe],
    ) -> Self {
        let mut days: Vec<PlanDayView> = Vec::new();
        for slot in &plan.slots {
            let Some(recipe) = recipes.iter().find(|r| r.id == slot.recipe_id) else {
                continue;
            };
            let planned = PlannedMealView {
                meal: slot.meal,
                recipe: PlannedRecipeView {
                    id: recipe.id.clone(),
                    name: recipe.name.clone(),
                    icon: recipe.icon.clone(),
                    minutes: recipe.minutes,
                },
            };
            match days.last_mut() {
                Some(day) if day.day == slot.day => day.meals.push(planned),
                _ => days.push(PlanDayView {
                    day: slot.day,
                    meals: vec![planned],
                }),
            }
        }

        let product = |id: &str| catalog.product(id);
        let items = plan
            .items
            .iter()
            .filter_map(|i| {
                let p = product(&i.product_id)?;
                Some(ShoppingItemView {
                    product_id: p.id.clone(),
                    name: p.name.clone(),
                    icon: p.icon.clone(),
                    unit: p.unit,
                    quantity: (i.quantity * 1000.0).round() / 1000.0,
                    store_id: i.store_id.clone(),
                    item_name: i.item_name.clone(),
                    package_size: i.package_size,
                    packages: i.packages,
                    price_cents: cents(i.price_cents),
                    total_cents: cents(i.total_cents),
                })
            })
            .collect();
        let pantry = plan
            .pantry
            .iter()
            .filter_map(|id| product(id))
            .map(|p| PantryItemView {
                product_id: p.id.clone(),
                name: p.name.clone(),
                icon: p.icon.clone(),
            })
            .collect();

        let portions = i64::from(request.people.max(1)) * i64::from(request.days.max(1));
        let most_expensive = plan
            .store_totals
            .iter()
            .filter_map(|s| s.total_cents)
            .max()
            .unwrap_or(plan.total_cents);
        Self {
            request: request.clone(),
            days,
            items,
            pantry,
            total_cents: cents(plan.total_cents),
            per_person_day_cents: cents(plan.total_cents / portions),
            budget_status: plan.budget_status,
            store_totals: plan
                .store_totals
                .iter()
                .map(|s| StoreTotalView {
                    store_id: s.store_id.clone(),
                    total_cents: s.total_cents.map(cents),
                    missing: s.missing.clone(),
                })
                .collect(),
            savings_cents: cents((most_expensive - plan.total_cents).max(0)),
        }
    }
}
