//! `host-sim` library root.
//!
//! Exports the simulator's core modules so they can be shared between the
//! binary entry point (`main.rs`) and integration/unit tests.

pub mod app;
pub mod dbc;
pub mod engine;
pub mod model;
pub mod protocol;
pub mod transport;
pub mod ui;
