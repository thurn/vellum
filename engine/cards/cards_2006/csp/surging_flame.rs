// Generated from the card store by `just card header`: notes go below the end marker.
//! Surging Flame {1}{R}
//! Instant
//!
//! Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may
//! cast spells with the same name as this spell from among those cards without paying their mana
//! costs. Put the rest on the bottom of your library.)
//! Surging Flame deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgingFlame
    .abilities(&[
        Ability::ripple(4),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
