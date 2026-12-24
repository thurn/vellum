// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanishing {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {U}{U}: Enchanted creature phases out. (While it's phased out, it's treated as though it doesn't
//! exist. It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (unread 0d287898ccf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vanishing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{U}{U}"))).effect(&phase_out(Objects::AttachedTo)),
    ])
    .card();
