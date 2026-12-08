//! Client bindings for the Spellkave world module.

pub mod action_economy_window;
pub mod manifest_diagnostics;
pub mod refusal;

#[rustfmt::skip]
mod module_bindings;

pub use module_bindings::*;
