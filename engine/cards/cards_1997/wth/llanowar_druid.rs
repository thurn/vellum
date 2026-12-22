// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Druid {1}{G}
//! Creature — Elf Druid, 1/2
//!
//! {T}, Sacrifice this creature: Untap all Forests.
// End of the generated card header.
// Phase draft 6722e859521b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarDruid
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .effect(&Effect::Untap(permanents(Filter::Subtype(Subtype::Forest))))])
    .card();
