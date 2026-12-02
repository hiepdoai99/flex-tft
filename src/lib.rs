pub mod data;
#[cfg(feature = "desktop")]
pub mod desktop;
pub mod engine;
pub mod model;
pub mod online;
#[cfg(not(target_arch = "wasm32"))]
pub mod storage;
#[cfg(target_arch = "wasm32")]
#[path = "web_storage.rs"]
pub mod storage;
#[cfg(feature = "desktop")]
pub mod ui;
#[cfg(all(target_arch = "wasm32", feature = "desktop"))]
mod web;
