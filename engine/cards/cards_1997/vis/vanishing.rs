// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanishing {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {U}{U}: Enchanted creature phases out. (While it's phased out, it's treated as though it doesn't
//! exist. It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Phase draft 0d287898ccf6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vanishing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{U}{U}"))).effect(&phase_out(Objects::AttachedTo)),
    ])
    .card();
