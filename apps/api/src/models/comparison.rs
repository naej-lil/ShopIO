//! Spec comparador/busqueda.

use crate::models::catalog::{Catalog, Offer, Product};

pub const MAX_RESULTS: usize = 60;

#[derive(Debug, Clone, Default)]
pub struct SearchFilters {
    pub q: Option<String>,
    pub category: Option<String>,
    pub store: Option<String>,
    pub min_price: Option<i32>,
    pub max_price: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct RankedOffer<'a> {
    pub offer: &'a Offer,
    pub unit_price_cents: i64,
    pub is_cheapest: bool,
}

#[derive(Debug, Clone)]
pub struct Comparison<'a> {
    pub product: &'a Product,
    pub offers: Vec<RankedOffer<'a>>,
}

/// Minúsculas y sin acentos, para buscar "platano" y encontrar "Plátanos".
#[must_use]
pub fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// CA2: orden por precio unitario; `is_cheapest` en todas las empatadas con la primera.
#[must_use]
pub fn rank_offers<'a>(catalog: &Catalog, offers: &'a [Offer]) -> Vec<RankedOffer<'a>> {
    let mut ranked: Vec<RankedOffer<'a>> = offers
        .iter()
        .map(|offer| RankedOffer {
            offer,
            unit_price_cents: offer.unit_price_cents(),
            is_cheapest: false,
        })
        .collect();
    ranked.sort_by_key(|r| {
        (
            r.unit_price_cents,
            catalog.store_position(&r.offer.store_id),
        )
    });
    if let Some(best) = ranked.first().map(|r| r.unit_price_cents) {
        for r in &mut ranked {
            r.is_cheapest = r.unit_price_cents == best;
        }
    }
    ranked
}

/// CA1, CA3, CA4, CA5, CA7.
#[must_use]
pub fn search<'a>(catalog: &'a Catalog, filters: &SearchFilters) -> Vec<Comparison<'a>> {
    let needle = filters
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(normalize);

    let mut results: Vec<Comparison<'a>> = catalog
        .products
        .values()
        .filter_map(|product| {
            let offers = catalog.offers_of(&product.id);
            if offers.is_empty() {
                return None;
            }
            if filters
                .category
                .as_deref()
                .is_some_and(|c| c != product.category_id)
            {
                return None;
            }
            if filters
                .store
                .as_deref()
                .is_some_and(|s| !offers.iter().any(|o| o.store_id == s))
            {
                return None;
            }
            if let Some(needle) = &needle {
                let matches = normalize(&product.name).contains(needle)
                    || offers
                        .iter()
                        .any(|o| normalize(&o.item_name).contains(needle));
                if !matches {
                    return None;
                }
            }
            if filters.min_price.is_some() || filters.max_price.is_some() {
                let min = filters.min_price.unwrap_or(0);
                let max = filters.max_price.unwrap_or(i32::MAX);
                if !offers.iter().any(|o| (min..=max).contains(&o.price_cents)) {
                    return None;
                }
            }
            Some(Comparison {
                product,
                offers: rank_offers(catalog, offers),
            })
        })
        .collect();

    results.sort_by(|a, b| {
        catalog
            .category_position(&a.product.category_id)
            .cmp(&catalog.category_position(&b.product.category_id))
            .then_with(|| normalize(&a.product.name).cmp(&normalize(&b.product.name)))
    });
    results.truncate(MAX_RESULTS);
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::catalog::{Animal, Unit, fixtures::*};

    fn sample() -> Catalog {
        let mut leche = product("leche", Unit::L, Animal::DairyEgg, false, &["leche"]);
        leche.name = "Leche entera".into();
        let mut platano = product("platano", Unit::Kg, Animal::None, false, &[]);
        platano.name = "Plátanos".into();
        platano.category_id = "frutas".into();
        let mut salmon = product("salmon", Unit::Kg, Animal::Fish, false, &[]);
        salmon.name = "Salmón".into();
        catalog(
            vec![leche, platano, salmon],
            vec![
                offer("mercadona", "leche", 1.0, 95),
                offer("carrefour", "leche", 1.0, 99),
                offer("dia", "leche", 1.0, 95),
                offer("mercadona", "platano", 1.0, 199),
                offer("carrefour", "platano", 1.0, 189),
                offer("mercadona", "salmon", 0.4, 599),
            ],
        )
    }

    fn ids(results: &[Comparison<'_>]) -> Vec<String> {
        results.iter().map(|c| c.product.id.clone()).collect()
    }

    #[test]
    fn search_ignores_case_and_accents() {
        // CA1
        let cat = sample();
        let q = |q: &str| SearchFilters {
            q: Some(q.into()),
            ..Default::default()
        };
        assert_eq!(ids(&search(&cat, &q("PLATANO"))), ["platano"]);
        assert_eq!(ids(&search(&cat, &q("salmon"))), ["salmon"]);
        // también por nombre comercial
        assert_eq!(ids(&search(&cat, &q("leche carrefour"))), ["leche"]);
        assert!(search(&cat, &q("chocolate")).is_empty());
    }

    #[test]
    fn offers_sorted_by_unit_price_with_ties_marked_cheapest() {
        // CA2
        let cat = sample();
        let results = search(
            &cat,
            &SearchFilters {
                q: Some("leche".into()),
                ..Default::default()
            },
        );
        let offers: Vec<(&str, bool)> = results[0]
            .offers
            .iter()
            .map(|r| (r.offer.store_id.as_str(), r.is_cheapest))
            .collect();
        assert_eq!(
            offers,
            [("mercadona", true), ("dia", true), ("carrefour", false)]
        );
    }

    #[test]
    fn filters_by_category_store_and_price_range() {
        let cat = sample();
        // CA3
        let f = SearchFilters {
            category: Some("frutas".into()),
            ..Default::default()
        };
        assert_eq!(ids(&search(&cat, &f)), ["platano"]);
        // CA5: Dia solo vende leche, pero se muestran todas sus ofertas
        let f = SearchFilters {
            store: Some("dia".into()),
            ..Default::default()
        };
        let r = search(&cat, &f);
        assert_eq!(ids(&r), ["leche"]);
        assert_eq!(r[0].offers.len(), 3);
        // CA4: extremos incluidos
        let f = SearchFilters {
            min_price: Some(189),
            max_price: Some(199),
            ..Default::default()
        };
        assert_eq!(ids(&search(&cat, &f)), ["platano"]);
        let f = SearchFilters {
            max_price: Some(95),
            ..Default::default()
        };
        assert_eq!(ids(&search(&cat, &f)), ["leche"]);
    }

    #[test]
    fn results_sorted_by_category_then_name() {
        // CA7: despensa (pos 1) antes que frutas (sin posición) y nombres alfabéticos
        let cat = sample();
        assert_eq!(
            ids(&search(&cat, &SearchFilters::default())),
            ["leche", "salmon", "platano"]
        );
    }
}
