// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostfire {2}{R}
//! Instant
//!
//! Ghostfire is colorless.
//! Ghostfire deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ghostfire
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .wordings(&[Wording::of(0).says_it_is_colorless()])
    .card();
