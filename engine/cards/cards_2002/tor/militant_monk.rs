// Generated from the card store by `just card header`: notes go below the end marker.
//! Militant Monk {1}{W}{W}
//! Creature — Human Monk Cleric, 2/1
//!
//! Vigilance
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft f78728d20488: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MilitantMonk
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
