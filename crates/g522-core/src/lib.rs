//! Lógica de G522 Control, sin GTK: hablar con headsetcontrol, perfiles, batería y reaplicación.
//!
//! La interfaz (`g522-control`) es una capa fina encima. Ver `docs/architecture.md`.

pub mod compat;
pub mod connection;
pub mod engine;
pub mod report;
pub mod settings;
