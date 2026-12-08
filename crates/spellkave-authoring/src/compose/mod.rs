//! Compose behavior rows through shared Rust functions so JavaScript callers
//! cannot drift by maintaining separate copies of namespace and shape logic.
//!
//! `cluster_rows` assembles the rows using the shape modules, shared id
//! derivation, live wiring and cross-cutting modifiers.

pub mod aoe;
pub mod clock;
pub mod cluster_rows;
pub mod ids;
pub mod live_wiring;
pub mod modifiers;
pub mod outcome_graph;
pub mod scheduled_zone;
pub mod single_target;
pub mod summon;
pub mod zone;
