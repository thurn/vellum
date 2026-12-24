// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Anchorite {2}{W}{W}
//! Creature — Elephant Cleric, 2/3
//!
//! {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (unread 8c4292262df8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LoxodonAnchorite
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();
