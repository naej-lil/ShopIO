use serde::Serialize;
use ts_rs::TS;

use crate::models::{
    catalog::{Category, Store, Unit},
    comparison::Comparison,
};

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct StoreView {
    pub id: String,
    pub name: String,
    pub color: String,
}

impl From<&Store> for StoreView {
    fn from(s: &Store) -> Self {
        Self {
            id: s.id.clone(),
            name: s.name.clone(),
            color: s.color.clone(),
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CategoryView {
    pub id: String,
    pub name: String,
    pub icon: String,
}

impl From<&Category> for CategoryView {
    fn from(c: &Category) -> Self {
        Self {
            id: c.id.clone(),
            name: c.name.clone(),
            icon: c.icon.clone(),
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct CatalogInfoView {
    pub demo: bool,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct OfferView {
    pub store_id: String,
    pub item_name: String,
    pub package_size: f64,
    pub price_cents: i32,
    pub unit_price_cents: i32,
    pub is_cheapest: bool,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ProductComparisonView {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub category_id: String,
    pub unit: Unit,
    pub offers: Vec<OfferView>,
}

impl From<&Comparison<'_>> for ProductComparisonView {
    fn from(c: &Comparison<'_>) -> Self {
        Self {
            id: c.product.id.clone(),
            name: c.product.name.clone(),
            icon: c.product.icon.clone(),
            category_id: c.product.category_id.clone(),
            unit: c.product.unit,
            offers: c
                .offers
                .iter()
                .map(|r| OfferView {
                    store_id: r.offer.store_id.clone(),
                    item_name: r.offer.item_name.clone(),
                    package_size: r.offer.package_size,
                    price_cents: r.offer.price_cents,
                    unit_price_cents: i32::try_from(r.unit_price_cents).unwrap_or(i32::MAX),
                    is_cheapest: r.is_cheapest,
                })
                .collect(),
        }
    }
}
