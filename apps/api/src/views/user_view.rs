use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    models::user::{Profile, SavedPlan, User},
    views::plan_view::{PlanRequestView, PlanView},
};

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct UserView {
    pub id: String,
    pub email: String,
    pub name: String,
}

impl From<&User> for UserView {
    fn from(u: &User) -> Self {
        Self {
            id: u.id.to_string(),
            email: u.email.clone(),
            name: u.name.clone(),
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct SessionView {
    pub access_token: String,
    pub refresh_token: String,
    pub user: UserView,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProfileView {
    pub household_size: i32,
    pub postal_code: String,
    pub preferred_store: String,
    pub meals: Vec<String>,
    pub diets: Vec<String>,
    pub allergens: Vec<String>,
    pub excluded_products: Vec<String>,
}

impl From<Profile> for ProfileView {
    fn from(p: Profile) -> Self {
        Self {
            household_size: p.household_size,
            postal_code: p.postal_code,
            preferred_store: p.preferred_store,
            meals: p.meals,
            diets: p.diets,
            allergens: p.allergens,
            excluded_products: p.excluded_products,
        }
    }
}

impl From<ProfileView> for Profile {
    fn from(p: ProfileView) -> Self {
        Self {
            household_size: p.household_size,
            postal_code: p.postal_code.trim().to_owned(),
            preferred_store: p.preferred_store,
            meals: p.meals,
            diets: p.diets,
            allergens: p.allergens,
            excluded_products: p.excluded_products,
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct MeView {
    pub user: UserView,
    pub profile: ProfileView,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
pub struct SavePlanRequest {
    pub name: String,
    pub request: PlanRequestView,
}

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct SavedPlanView {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub plan: PlanView,
}

impl TryFrom<SavedPlan> for SavedPlanView {
    type Error = serde_json::Error;

    fn try_from(p: SavedPlan) -> Result<Self, Self::Error> {
        Ok(Self {
            id: p.id.to_string(),
            name: p.name,
            created_at: p.created_at.to_rfc3339(),
            plan: serde_json::from_value(p.plan)?,
        })
    }
}
