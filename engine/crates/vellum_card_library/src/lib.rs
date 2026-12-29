//! The rules library's hand-written scenarios, compiled apart from `vellum_card_checks` and
//! the set crates.
//!
//! These modules are static `Scenario` data. Compiling them in their own crate at `opt-level = 0`
//! keeps editing a library scenario from rebuilding the scenario generator and checks, and keeps
//! editing `derive`, `mutation`, `vellum_card_text`, `vellum_card_mutants` or `vellum_kernel` from
//! rebuilding or optimizing them.
//!
//! The sources stay in `vellum_cards/src/library`, where the card tools and checks name them by
//! path. Other crates reach them through `vellum_cards::library`.

#[path = "../../vellum_cards/src/library/mod.rs"]
pub mod library;

pub(crate) use vellum_card_names::names;
pub(crate) use vellum_card_shared::{props, tokens};
