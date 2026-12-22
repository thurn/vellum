// Generated from the card store by `just card header`: notes go below the end marker.
//! Armory Veteran {1}{R}
//! Creature — Orc Warrior, 2/2
//!
//! As long as this creature is equipped, it has menace. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Phase draft 30518866199f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoryVeteran
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
