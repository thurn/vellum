// Generated from the card store by `just card header`: notes go below the end marker.
//! Flight of Fancy {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw two cards.
//! Enchanted creature has flying.
// End of the generated card header.
// Phase draft b3011b3f506b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlightOfFancy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
