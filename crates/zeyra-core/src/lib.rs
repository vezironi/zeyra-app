//! Zeyra'nın Tauri'den bağımsız çekirdeği: tarama, güvenlik, çöp ve geçmiş.
pub mod app;
pub mod apps;
pub mod care;
pub mod duplicates;
pub mod engine;
pub mod error;
pub mod files;
pub mod health;
pub mod history;
pub mod icons;
pub mod index;
pub mod model;
pub mod platform;
pub mod privacy;
pub mod rules;
pub mod safety;
pub mod scan;
pub mod security;
pub mod settings;
pub mod startup;
pub mod trash;

pub use error::CoreError;
pub use model::*;
