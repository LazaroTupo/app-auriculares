//! Lógica de G522 Control, sin GTK: hablar con headsetcontrol, perfiles, batería y reaplicación.
//!
//! La interfaz (`g522-control`) es una capa fina encima. Ver `docs/architecture.md`.

pub mod ajustes;
pub mod almacen;
pub mod battery;
pub mod compat;
pub mod connection;
pub mod ecualizador;
pub mod engine;
pub mod monitor;
pub mod parametrico;
pub mod report;
pub mod settings;
pub mod textos;
