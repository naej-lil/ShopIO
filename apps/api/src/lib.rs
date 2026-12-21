//! `ShopIO` API — arquitectura MVC.
//!
//! - `models`      → dominio, reglas de negocio y acceso a datos (`SQLx`).
//! - `views`       → representación de salida (DTOs serializables, exportados a TS).
//! - `controllers` → handlers HTTP: extraen la entrada, llaman al modelo y devuelven una vista.
//! - `routes`      → único punto donde se mapean rutas a controladores.

pub mod config;
pub mod controllers;
pub mod error;
pub mod models;
pub mod routes;
pub mod state;
pub mod views;

pub use routes::app;
