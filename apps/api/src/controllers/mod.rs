//! Controladores: finos. Extraen la entrada, delegan en el modelo y devuelven una vista.
//! Los errores HTTP de cada handler están documentados en el contrato de su spec.
#![allow(clippy::missing_errors_doc)]
pub mod auth_controller;
pub mod catalog_controller;
pub mod health_controller;
pub mod plan_controller;
pub mod profile_controller;
pub mod recipe_controller;
