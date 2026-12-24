// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent Ancestor {2}{W}
//! Creature — Spirit, 0/4
//!
//! Defender (This creature can't attack.)
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (unread b94443da1f78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BenevolentAncestor
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
