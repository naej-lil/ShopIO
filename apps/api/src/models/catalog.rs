//! Spec catalogo/productos-y-precios.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use ts_rs::TS;

use crate::error::AppResult;

#[derive(Debug, Clone, FromRow)]
pub struct Store {
    pub id: String,
    pub name: String,
    pub color: String,
    pub position: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub position: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Unit {
    Kg,
    L,
    Ud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Animal {
    None,
    DairyEgg,
    Meat,
    Fish,
}

#[derive(Debug, Clone)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub category_id: String,
    pub unit: Unit,
    pub animal: Animal,
    pub pantry: bool,
    pub allergens: Vec<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Offer {
    pub store_id: String,
    pub product_id: String,
    pub item_name: String,
    pub package_size: f64,
    pub price_cents: i32,
}

impl Offer {
    /// Precio por kg/L/ud en céntimos (CA3).
    #[must_use]
    pub fn unit_price_cents(&self) -> i64 {
        unit_price_cents(self.price_cents, self.package_size)
    }

    /// Envases enteros necesarios para cubrir `quantity`.
    #[must_use]
    pub fn packages_for(&self, quantity: f64) -> u32 {
        if quantity <= 0.0 {
            return 0;
        }
        // Tolerancia para evitar que 0.30000000004 / 0.3 pida 2 envases.
        let packages = (quantity / self.package_size - 1e-9).ceil();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let packages = packages.max(1.0) as u32;
        packages
    }

    /// Lo que cuesta comprar `quantity` en envases enteros.
    #[must_use]
    pub fn cost_for(&self, quantity: f64) -> i64 {
        i64::from(self.packages_for(quantity)) * i64::from(self.price_cents)
    }
}

#[must_use]
pub fn unit_price_cents(price_cents: i32, package_size: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation)]
    let value = (f64::from(price_cents) / package_size).round() as i64;
    value
}

/// Catálogo completo en memoria: productos, ofertas por producto y cadenas.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    pub stores: Vec<Store>,
    pub categories: Vec<Category>,
    pub products: BTreeMap<String, Product>,
    pub offers: HashMap<String, Vec<Offer>>,
}

impl Catalog {
    #[must_use]
    pub fn product(&self, id: &str) -> Option<&Product> {
        self.products.get(id)
    }

    #[must_use]
    pub fn offers_of(&self, product_id: &str) -> &[Offer] {
        self.offers.get(product_id).map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn offer_in(&self, product_id: &str, store_id: &str) -> Option<&Offer> {
        self.offers_of(product_id)
            .iter()
            .find(|o| o.store_id == store_id)
    }

    #[must_use]
    pub fn store(&self, id: &str) -> Option<&Store> {
        self.stores.iter().find(|s| s.id == id)
    }

    #[must_use]
    pub fn store_position(&self, id: &str) -> i32 {
        self.store(id).map_or(i32::MAX, |s| s.position)
    }

    #[must_use]
    pub fn category_position(&self, id: &str) -> i32 {
        self.categories
            .iter()
            .find(|c| c.id == id)
            .map_or(i32::MAX, |c| c.position)
    }

    /// Oferta con la que sale más barato comprar `quantity` (empates: orden de cadena).
    #[must_use]
    pub fn cheapest_offer_for(&self, product_id: &str, quantity: f64) -> Option<&Offer> {
        self.offers_of(product_id)
            .iter()
            .min_by_key(|o| (o.cost_for(quantity), self.store_position(&o.store_id)))
    }

    /// # Errors
    /// Error de base de datos.
    pub async fn load(db: &PgPool) -> AppResult<Self> {
        let stores = sqlx::query_as::<_, Store>(
            "SELECT id, name, color, position FROM stores ORDER BY position",
        )
        .fetch_all(db)
        .await?;
        let categories = sqlx::query_as::<_, Category>(
            "SELECT id, name, icon, position FROM categories ORDER BY position",
        )
        .fetch_all(db)
        .await?;

        let rows = sqlx::query_as::<_, (String, String, String, String, String, String, bool, Vec<String>)>(
            "SELECT p.id, p.name, p.icon, p.category_id, p.unit, p.animal, p.pantry,
                    COALESCE(array_agg(pa.allergen_id) FILTER (WHERE pa.allergen_id IS NOT NULL), '{}')
             FROM products p
             LEFT JOIN product_allergens pa ON pa.product_id = p.id
             GROUP BY p.id",
        )
        .fetch_all(db)
        .await?;
        let products = rows
            .into_iter()
            .map(
                |(id, name, icon, category_id, unit, animal, pantry, allergens)| {
                    let product = Product {
                        id: id.clone(),
                        name,
                        icon,
                        category_id,
                        unit: match unit.as_str() {
                            "kg" => Unit::Kg,
                            "l" => Unit::L,
                            _ => Unit::Ud,
                        },
                        animal: match animal.as_str() {
                            "dairy_egg" => Animal::DairyEgg,
                            "meat" => Animal::Meat,
                            "fish" => Animal::Fish,
                            _ => Animal::None,
                        },
                        pantry,
                        allergens,
                    };
                    (id, product)
                },
            )
            .collect();

        let mut offers: HashMap<String, Vec<Offer>> = HashMap::new();
        for offer in sqlx::query_as::<_, Offer>(
            "SELECT store_id, product_id, item_name, package_size, price_cents FROM offers WHERE zone = 'ES'",
        )
        .fetch_all(db)
        .await?
        {
            offers.entry(offer.product_id.clone()).or_default().push(offer);
        }

        Ok(Self {
            stores,
            categories,
            products,
            offers,
        })
    }
}

/// CA4: ¿son de ejemplo los precios?
///
/// # Errors
/// Error de base de datos.
pub async fn is_demo(db: &PgPool) -> AppResult<bool> {
    let value: Option<String> =
        sqlx::query_scalar("SELECT value FROM catalog_meta WHERE key = 'demo'")
            .fetch_optional(db)
            .await?;
    Ok(value.as_deref() == Some("true"))
}

#[cfg(test)]
pub mod fixtures {
    //! Catálogo pequeño para tests de modelos.
    #![allow(clippy::must_use_candidate)]
    use super::*;

    pub fn product(
        id: &str,
        unit: Unit,
        animal: Animal,
        pantry: bool,
        allergens: &[&str],
    ) -> Product {
        Product {
            id: id.into(),
            name: id.into(),
            icon: "package".into(),
            category_id: "despensa".into(),
            unit,
            animal,
            pantry,
            allergens: allergens.iter().map(|a| (*a).to_string()).collect(),
        }
    }

    pub fn offer(store: &str, product: &str, size: f64, price: i32) -> Offer {
        Offer {
            store_id: store.into(),
            product_id: product.into(),
            item_name: format!("{product} {store}"),
            package_size: size,
            price_cents: price,
        }
    }

    pub fn catalog(products: Vec<Product>, offers: Vec<Offer>) -> Catalog {
        let stores = ["mercadona", "carrefour", "dia"]
            .iter()
            .zip(1..)
            .map(|(id, position)| Store {
                id: (*id).into(),
                name: (*id).into(),
                color: "teal".into(),
                position,
            })
            .collect();
        let mut by_product: HashMap<String, Vec<Offer>> = HashMap::new();
        for o in offers {
            by_product.entry(o.product_id.clone()).or_default().push(o);
        }
        Catalog {
            stores,
            categories: vec![Category {
                id: "despensa".into(),
                name: "Despensa".into(),
                icon: "package".into(),
                position: 1,
            }],
            products: products.into_iter().map(|p| (p.id.clone(), p)).collect(),
            offers: by_product,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

    #[test]
    fn unit_price_is_price_over_package_size_rounded() {
        // CA3: 3,49 € / 3 kg = 1,163 → 116 céntimos/kg
        assert_eq!(offer("m", "patata", 3.0, 349).unit_price_cents(), 116);
        assert_eq!(offer("m", "ajo", 0.25, 115).unit_price_cents(), 460);
    }

    #[test]
    fn packages_round_up_with_float_tolerance() {
        let o = offer("m", "x", 0.3, 100);
        assert_eq!(o.packages_for(0.3), 1);
        assert_eq!(o.packages_for(0.1 + 0.2), 1);
        assert_eq!(o.packages_for(0.31), 2);
        assert_eq!(o.packages_for(0.0), 0);
        assert_eq!(o.cost_for(0.61), 300);
    }

    #[test]
    fn cheapest_offer_considers_whole_packages() {
        let cat = catalog(
            vec![product("patata", Unit::Kg, Animal::None, false, &[])],
            vec![
                offer("mercadona", "patata", 3.0, 349),
                offer("carrefour", "patata", 2.0, 218),
            ],
        );
        // 1 kg: Carrefour (2,18) gana a Mercadona (3,49)
        assert_eq!(
            cat.cheapest_offer_for("patata", 1.0).unwrap().store_id,
            "carrefour"
        );
        // 2,5 kg: Carrefour necesita 2 envases (4,36) → Mercadona (3,49)
        assert_eq!(
            cat.cheapest_offer_for("patata", 2.5).unwrap().store_id,
            "mercadona"
        );
    }
}
