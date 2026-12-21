//! Spec planificador/plan-semanal. Modelo puro: no toca la base de datos.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::{
    catalog::{Catalog, Offer},
    recipe::{Diet, Meal, Recipe, Restrictions},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum StoreMode {
    Multi,
    Single,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum BudgetStatus {
    Within,
    Under,
    Over,
}

#[derive(Debug, Clone)]
pub struct PlanRequest {
    pub budget_min_cents: i64,
    pub budget_max_cents: i64,
    pub people: u32,
    pub days: u32,
    pub meals: Vec<Meal>,
    pub diets: Vec<Diet>,
    pub allergens: Vec<String>,
    pub excluded_products: Vec<String>,
    pub store_mode: StoreMode,
    pub store: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Invalid(String),
    NoRecipes(Meal),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    pub day: u32,
    pub meal: Meal,
    pub recipe_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShoppingItem {
    pub product_id: String,
    pub quantity: f64,
    pub store_id: String,
    pub item_name: String,
    pub package_size: f64,
    pub packages: u32,
    pub price_cents: i64,
    pub total_cents: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoreTotal {
    pub store_id: String,
    pub total_cents: Option<i64>,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub slots: Vec<Slot>,
    pub items: Vec<ShoppingItem>,
    pub pantry: Vec<String>,
    pub total_cents: i64,
    pub store_totals: Vec<StoreTotal>,
    pub budget_status: BudgetStatus,
}

/// CA11: validación de rangos.
///
/// # Errors
/// `PlanError::Invalid` con un mensaje en español.
pub fn validate(request: &PlanRequest, catalog: &Catalog) -> Result<(), PlanError> {
    let fail = |msg: &str| Err(PlanError::Invalid(msg.to_owned()));
    if !(1..=12).contains(&request.people) {
        return fail("Indica entre 1 y 12 personas");
    }
    if !(1..=14).contains(&request.days) {
        return fail("Indica entre 1 y 14 días");
    }
    if request.meals.is_empty() || request.meals.len() > 4 {
        return fail("Elige al menos una comida del día");
    }
    if request.budget_min_cents < 0 || request.budget_max_cents <= 0 {
        return fail("El presupuesto tiene que ser mayor que 0 €");
    }
    if request.budget_min_cents > request.budget_max_cents {
        return fail("El presupuesto mínimo no puede ser mayor que el máximo");
    }
    if request.store_mode == StoreMode::Single {
        match request.store.as_deref() {
            None | Some("") => return fail("Elige un supermercado"),
            Some(id) if catalog.store(id).is_none() => return fail("Ese supermercado no existe"),
            Some(_) => {}
        }
    }
    Ok(())
}

/// Lista de la compra acumulada: cantidad necesaria por producto (sin básicos).
type Needs = std::collections::BTreeMap<String, f64>;

struct Planner<'a> {
    catalog: &'a Catalog,
    request: &'a PlanRequest,
}

impl Planner<'_> {
    fn store(&self) -> Option<&str> {
        match self.request.store_mode {
            StoreMode::Single => self.request.store.as_deref(),
            StoreMode::Multi => None,
        }
    }

    /// Oferta elegida para comprar `quantity` de un producto según el modo.
    fn offer_for(&self, product_id: &str, quantity: f64) -> Option<&Offer> {
        match self.store() {
            Some(store) => self.catalog.offer_in(product_id, store),
            None => self.catalog.cheapest_offer_for(product_id, quantity),
        }
    }

    fn product_cost(&self, product_id: &str, quantity: f64) -> i64 {
        self.offer_for(product_id, quantity)
            .map_or(0, |o| o.cost_for(quantity))
    }

    fn is_pantry(&self, product_id: &str) -> bool {
        self.catalog.product(product_id).is_none_or(|p| p.pantry)
    }

    /// Cantidades que añade una receta (escaladas y sin básicos).
    fn additions<'r>(&self, recipe: &'r Recipe) -> Vec<(&'r str, f64)> {
        recipe
            .scaled(self.request.people)
            .into_iter()
            .filter(|(i, _)| !self.is_pantry(&i.product_id))
            .map(|(i, q)| (i.product_id.as_str(), q))
            .collect()
    }

    /// CA9: lo que cuesta de más añadir la receta a la lista actual.
    fn marginal_cost(&self, needs: &Needs, recipe: &Recipe) -> i64 {
        self.additions(recipe)
            .into_iter()
            .map(|(product, qty)| {
                let current = needs.get(product).copied().unwrap_or(0.0);
                self.product_cost(product, current + qty) - self.product_cost(product, current)
            })
            .sum()
    }

    fn add(&self, needs: &mut Needs, recipe: &Recipe) {
        for (product, qty) in self.additions(recipe) {
            *needs.entry(product.to_owned()).or_default() += qty;
        }
    }

    fn available(&self, recipe: &Recipe) -> bool {
        self.store().is_none_or(|store| {
            recipe
                .ingredients
                .iter()
                .filter(|i| !self.is_pantry(&i.product_id))
                .all(|i| self.catalog.offer_in(&i.product_id, store).is_some())
        })
    }

    /// Asigna recetas a los huecos. `variety` prioriza no repetir; si no, solo el coste.
    fn assign(&self, candidates: &[(Meal, Vec<&Recipe>)], variety: bool) -> (Vec<Slot>, Needs) {
        let mut slots = Vec::new();
        let mut needs = Needs::new();
        let mut uses: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
        let mut previous: std::collections::HashMap<Meal, &str> = std::collections::HashMap::new();

        for day in 1..=self.request.days {
            for (meal, options) in candidates {
                let last = previous.get(meal).copied();
                let pick = options
                    .iter()
                    .filter(|r| options.len() == 1 || Some(r.id.as_str()) != last)
                    .min_by_key(|r| {
                        let times = if variety {
                            uses.get(r.id.as_str()).copied().unwrap_or(0)
                        } else {
                            0
                        };
                        (times, self.marginal_cost(&needs, r), r.id.clone())
                    })
                    .copied()
                    .expect("hay al menos una candidata");
                self.add(&mut needs, pick);
                *uses.entry(pick.id.as_str()).or_default() += 1;
                previous.insert(*meal, pick.id.as_str());
                slots.push(Slot {
                    day,
                    meal: *meal,
                    recipe_id: pick.id.clone(),
                });
            }
        }
        (slots, needs)
    }

    fn shopping_list(&self, needs: &Needs) -> Vec<ShoppingItem> {
        needs
            .iter()
            .filter_map(|(product, &quantity)| {
                let offer = self.offer_for(product, quantity)?;
                let packages = offer.packages_for(quantity);
                Some(ShoppingItem {
                    product_id: product.clone(),
                    quantity,
                    store_id: offer.store_id.clone(),
                    item_name: offer.item_name.clone(),
                    package_size: offer.package_size,
                    packages,
                    price_cents: i64::from(offer.price_cents),
                    total_cents: offer.cost_for(quantity),
                })
            })
            .collect()
    }

    fn store_totals(&self, needs: &Needs) -> Vec<StoreTotal> {
        self.catalog
            .stores
            .iter()
            .map(|store| {
                let mut total = 0;
                let mut missing = Vec::new();
                for (product, &qty) in needs {
                    match self.catalog.offer_in(product, &store.id) {
                        Some(offer) => total += offer.cost_for(qty),
                        None => missing.push(product.clone()),
                    }
                }
                StoreTotal {
                    store_id: store.id.clone(),
                    total_cents: missing.is_empty().then_some(total),
                    missing,
                }
            })
            .collect()
    }
}

/// Genera el plan (algoritmo de la spec).
///
/// # Errors
/// `PlanError::Invalid` si la petición no es válida, `PlanError::NoRecipes` si una comida
/// no tiene ninguna receta apta.
pub fn plan(
    request: &PlanRequest,
    catalog: &Catalog,
    recipes: &[Recipe],
) -> Result<Plan, PlanError> {
    validate(request, catalog)?;
    let planner = Planner { catalog, request };
    let restrictions = Restrictions {
        diets: request.diets.clone(),
        allergens: request.allergens.clone(),
        excluded_products: request.excluded_products.clone(),
    };

    let mut meals = request.meals.clone();
    meals.sort();
    meals.dedup();
    let mut candidates = Vec::new();
    for meal in meals {
        let options: Vec<&Recipe> = recipes
            .iter()
            .filter(|r| r.meals.contains(&meal))
            .filter(|r| r.complies(catalog, &restrictions))
            .filter(|r| planner.available(r))
            .collect();
        if options.is_empty() {
            return Err(PlanError::NoRecipes(meal));
        }
        candidates.push((meal, options));
    }

    let cost = |needs: &Needs| {
        planner
            .shopping_list(needs)
            .iter()
            .map(|i| i.total_cents)
            .sum::<i64>()
    };
    let (mut slots, mut needs) = planner.assign(&candidates, true);
    if cost(&needs) > request.budget_max_cents {
        let (cheap_slots, cheap_needs) = planner.assign(&candidates, false);
        if cost(&cheap_needs) < cost(&needs) {
            slots = cheap_slots;
            needs = cheap_needs;
        }
    }

    let items = planner.shopping_list(&needs);
    let total_cents = items.iter().map(|i| i.total_cents).sum();
    let mut pantry: Vec<String> = slots
        .iter()
        .filter_map(|s| recipes.iter().find(|r| r.id == s.recipe_id))
        .flat_map(|r| r.ingredients.iter())
        .filter(|i| planner.is_pantry(&i.product_id))
        .map(|i| i.product_id.clone())
        .collect();
    pantry.sort();
    pantry.dedup();

    let budget_status = if total_cents > request.budget_max_cents {
        BudgetStatus::Over
    } else if total_cents < request.budget_min_cents {
        BudgetStatus::Under
    } else {
        BudgetStatus::Within
    };

    Ok(Plan {
        store_totals: planner.store_totals(&needs),
        slots,
        items,
        pantry,
        total_cents,
        budget_status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        catalog::{Animal, Unit, fixtures::*},
        recipe::fixtures::recipe,
    };

    fn cat() -> Catalog {
        catalog(
            vec![
                product("arroz", Unit::Kg, Animal::None, false, &[]),
                product("tomate", Unit::Kg, Animal::None, false, &[]),
                product("huevos", Unit::Ud, Animal::DairyEgg, false, &["huevo"]),
                product("pollo", Unit::Kg, Animal::Meat, false, &[]),
                product("pasta", Unit::Kg, Animal::None, false, &["gluten"]),
                product("salmon", Unit::Kg, Animal::Fish, false, &["pescado"]),
                product("pan", Unit::Ud, Animal::None, false, &["gluten"]),
                product("sal", Unit::Kg, Animal::None, true, &[]),
            ],
            vec![
                offer("mercadona", "arroz", 1.0, 135),
                offer("carrefour", "arroz", 1.0, 150),
                offer("dia", "arroz", 1.0, 120),
                offer("mercadona", "tomate", 1.0, 229),
                offer("carrefour", "tomate", 1.0, 199),
                offer("dia", "tomate", 1.0, 249),
                offer("mercadona", "huevos", 12.0, 245),
                offer("carrefour", "huevos", 6.0, 130),
                offer("dia", "huevos", 12.0, 239),
                offer("mercadona", "pollo", 1.0, 345),
                offer("carrefour", "pollo", 1.0, 360),
                offer("dia", "pollo", 1.0, 330),
                offer("mercadona", "pasta", 0.5, 75),
                offer("carrefour", "pasta", 0.5, 79),
                offer("dia", "pasta", 0.5, 70),
                offer("mercadona", "salmon", 0.4, 599),
                offer("carrefour", "salmon", 0.4, 620),
                offer("mercadona", "pan", 1.0, 55),
                offer("carrefour", "pan", 1.0, 60),
                offer("dia", "pan", 1.0, 50),
                offer("mercadona", "sal", 1.0, 35),
            ],
        )
    }

    fn recipes() -> Vec<Recipe> {
        vec![
            recipe(
                "arroz-tomate",
                &[Meal::Comida, Meal::Cena],
                4,
                &[("arroz", 0.32), ("tomate", 0.4), ("sal", 0.01)],
            ),
            recipe(
                "tortilla",
                &[Meal::Comida, Meal::Cena],
                4,
                &[("huevos", 6.0), ("tomate", 0.2), ("sal", 0.01)],
            ),
            recipe(
                "pollo-arroz",
                &[Meal::Comida],
                4,
                &[("pollo", 0.8), ("arroz", 0.3)],
            ),
            recipe(
                "pasta-tomate",
                &[Meal::Comida, Meal::Cena],
                4,
                &[("pasta", 0.4), ("tomate", 0.4)],
            ),
            recipe("salmon", &[Meal::Cena], 4, &[("salmon", 0.6)]),
            recipe(
                "tostadas",
                &[Meal::Desayuno],
                4,
                &[("pan", 1.0), ("tomate", 0.3)],
            ),
        ]
    }

    fn request() -> PlanRequest {
        PlanRequest {
            budget_min_cents: 0,
            budget_max_cents: 10_000,
            people: 2,
            days: 3,
            meals: vec![Meal::Comida, Meal::Cena],
            diets: vec![],
            allergens: vec![],
            excluded_products: vec![],
            store_mode: StoreMode::Multi,
            store: None,
        }
    }

    fn recipe_of<'a>(recipes: &'a [Recipe], id: &str) -> &'a Recipe {
        recipes.iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn fills_every_slot_with_a_recipe_for_that_meal() {
        // CA1
        let rs = recipes();
        let p = plan(&request(), &cat(), &rs).unwrap();
        assert_eq!(p.slots.len(), 6);
        for (i, slot) in p.slots.iter().enumerate() {
            let expected_day = u32::try_from(i / 2).unwrap() + 1;
            assert_eq!(slot.day, expected_day);
            assert_eq!(slot.meal, [Meal::Comida, Meal::Cena][i % 2]);
            assert!(recipe_of(&rs, &slot.recipe_id).meals.contains(&slot.meal));
        }
    }

    #[test]
    fn never_uses_recipes_that_break_restrictions() {
        // CA2
        let rs = recipes();
        let c = cat();
        let mut req = request();
        req.diets = vec![Diet::Vegetariana];
        req.allergens = vec!["gluten".into()];
        req.excluded_products = vec!["huevos".into()];
        let p = plan(&req, &c, &rs).unwrap();
        for slot in &p.slots {
            assert_eq!(slot.recipe_id, "arroz-tomate", "{slot:?}");
        }
    }

    #[test]
    fn scales_quantities_and_buys_whole_packages() {
        // CA3 + CA4: 1 día, solo comida, solo pollo-arroz para 2 personas (raciones base 4)
        let rs = vec![recipe(
            "pollo-arroz",
            &[Meal::Comida],
            4,
            &[("pollo", 0.8), ("arroz", 0.3)],
        )];
        let mut req = request();
        req.days = 1;
        req.meals = vec![Meal::Comida];
        let p = plan(&req, &cat(), &rs).unwrap();
        let pollo = p.items.iter().find(|i| i.product_id == "pollo").unwrap();
        assert!((pollo.quantity - 0.4).abs() < 1e-9);
        assert_eq!(pollo.packages, 1);
        assert_eq!(pollo.store_id, "dia");
        assert_eq!(pollo.total_cents, 330);
    }

    #[test]
    fn aggregates_quantities_across_recipes() {
        // CA3: 3 días × tortilla para 4 personas → 18 huevos → Mercadona/Dia docenas o Carrefour medias
        let rs = vec![recipe("tortilla", &[Meal::Comida], 4, &[("huevos", 6.0)])];
        let mut req = request();
        req.people = 4;
        req.meals = vec![Meal::Comida];
        let p = plan(&req, &cat(), &rs).unwrap();
        let huevos = p.items.iter().find(|i| i.product_id == "huevos").unwrap();
        assert!((huevos.quantity - 18.0).abs() < 1e-9);
        // 18 huevos: Carrefour 3×6 = 3,90 € es lo más barato (Dia 2×12 = 4,78 €)
        assert_eq!(
            (
                huevos.store_id.as_str(),
                huevos.packages,
                huevos.total_cents
            ),
            ("carrefour", 3, 390)
        );
    }

    #[test]
    fn single_store_mode_buys_everything_there_and_skips_unavailable_recipes() {
        // CA5: Dia no vende salmón
        let rs = recipes();
        let mut req = request();
        req.store_mode = StoreMode::Single;
        req.store = Some("dia".into());
        let p = plan(&req, &cat(), &rs).unwrap();
        assert!(p.items.iter().all(|i| i.store_id == "dia"));
        assert!(p.slots.iter().all(|s| s.recipe_id != "salmon"));
    }

    #[test]
    fn pantry_items_do_not_count() {
        // CA6 (y catalogo/productos-y-precios CA5)
        let rs = vec![recipe(
            "arroz-tomate",
            &[Meal::Comida],
            4,
            &[("arroz", 0.32), ("sal", 0.01)],
        )];
        let mut req = request();
        req.days = 1;
        req.meals = vec![Meal::Comida];
        let p = plan(&req, &cat(), &rs).unwrap();
        assert_eq!(p.pantry, ["sal"]);
        assert!(p.items.iter().all(|i| i.product_id != "sal"));
        assert_eq!(p.total_cents, 120);
    }

    #[test]
    fn store_totals_compare_same_list_in_each_store() {
        // CA7
        let rs = vec![recipe("salmon", &[Meal::Cena], 4, &[("salmon", 0.6)])];
        let mut req = request();
        req.days = 1;
        req.meals = vec![Meal::Cena];
        let p = plan(&req, &cat(), &rs).unwrap();
        // 0,3 kg → 1 envase de 0,4 kg
        assert_eq!(
            p.store_totals,
            [
                StoreTotal {
                    store_id: "mercadona".into(),
                    total_cents: Some(599),
                    missing: vec![]
                },
                StoreTotal {
                    store_id: "carrefour".into(),
                    total_cents: Some(620),
                    missing: vec![]
                },
                StoreTotal {
                    store_id: "dia".into(),
                    total_cents: None,
                    missing: vec!["salmon".into()]
                },
            ]
        );
    }

    #[test]
    fn budget_status_reflects_min_and_max() {
        // CA8
        let rs = recipes();
        let c = cat();
        let total = plan(&request(), &c, &rs).unwrap().total_cents;
        let with = |min, max| {
            let mut r = request();
            r.budget_min_cents = min;
            r.budget_max_cents = max;
            plan(&r, &c, &rs).unwrap().budget_status
        };
        assert_eq!(with(0, total), BudgetStatus::Within);
        assert_eq!(with(total + 1, total + 100), BudgetStatus::Under);
        // Por debajo de lo que cuesta incluso el plan más barato
        assert_eq!(with(0, 1), BudgetStatus::Over);
    }

    #[test]
    fn prefers_variety_and_shared_ingredients() {
        // CA9: nunca la misma receta en el mismo tipo de comida dos días seguidos
        let rs = recipes();
        let p = plan(&request(), &cat(), &rs).unwrap();
        for meal in [Meal::Comida, Meal::Cena] {
            let ids: Vec<_> = p
                .slots
                .iter()
                .filter(|s| s.meal == meal)
                .map(|s| &s.recipe_id)
                .collect();
            for pair in ids.windows(2) {
                assert_ne!(pair[0], pair[1], "{meal:?}: {ids:?}");
            }
        }
    }

    #[test]
    fn over_budget_falls_back_to_cheapest_plan() {
        // CA9: con un presupuesto muy justo se repiten las recetas más baratas
        let rs = recipes();
        let c = cat();
        let variety = plan(&request(), &c, &rs).unwrap();
        let mut req = request();
        req.budget_max_cents = 1;
        let cheap = plan(&req, &c, &rs).unwrap();
        assert!(cheap.total_cents <= variety.total_cents);
    }

    #[test]
    fn is_deterministic() {
        let rs = recipes();
        let c = cat();
        assert_eq!(plan(&request(), &c, &rs), plan(&request(), &c, &rs));
    }

    #[test]
    fn errors_when_a_meal_has_no_recipes() {
        // CA10
        let mut req = request();
        req.meals = vec![Meal::Merienda];
        assert_eq!(
            plan(&req, &cat(), &recipes()),
            Err(PlanError::NoRecipes(Meal::Merienda))
        );
    }

    #[test]
    fn validates_ranges() {
        // CA11
        let c = cat();
        let invalid = |f: fn(&mut PlanRequest)| {
            let mut r = request();
            f(&mut r);
            matches!(validate(&r, &c), Err(PlanError::Invalid(_)))
        };
        assert!(validate(&request(), &c).is_ok());
        assert!(invalid(|r| r.people = 0));
        assert!(invalid(|r| r.people = 13));
        assert!(invalid(|r| r.days = 0));
        assert!(invalid(|r| r.days = 15));
        assert!(invalid(|r| r.meals.clear()));
        assert!(invalid(|r| r.budget_max_cents = 0));
        assert!(invalid(|r| r.budget_min_cents = 20_000));
        assert!(invalid(|r| r.budget_min_cents = -1));
        assert!(invalid(|r| r.store_mode = StoreMode::Single));
        assert!(invalid(|r| {
            r.store_mode = StoreMode::Single;
            r.store = Some("lidl".into());
        }));
    }
}
