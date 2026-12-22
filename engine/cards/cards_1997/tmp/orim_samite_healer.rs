// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim, Samite Healer {1}{W}{W}
//! Legendary Creature — Human Cleric, 1/3
//!
//! {T}: Prevent the next 3 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft e07fe567e875: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::OrimSamiteHealer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 3))])
    .card();
