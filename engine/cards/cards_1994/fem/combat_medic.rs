// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Medic {2}{W}
//! Creature — Human Cleric Soldier, 0/2
//!
//! {1}{W}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft fa9d8edea094: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CombatMedic
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
