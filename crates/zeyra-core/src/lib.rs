//! Zeyra'nın Tauri'den bağımsız çekirdeği: tarama, güvenlik, çöp ve geçmiş.
pub mod app;
pub mod engine;
pub mod error;
pub mod history;
pub mod model;
pub mod platform;
pub mod rules;
pub mod safety;
pub mod scan;
pub mod settings;
pub mod trash;
pub mod usage;

pub use error::CoreError;
pub use model::*;
