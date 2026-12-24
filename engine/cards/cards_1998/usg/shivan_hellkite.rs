// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Hellkite {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {1}{R}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 11f5b6cf744c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
