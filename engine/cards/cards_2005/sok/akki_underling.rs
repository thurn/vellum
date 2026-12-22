// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Underling {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! As long as you have seven or more cards in hand, this creature gets +2/+1 and has first strike.
// End of the generated card header.
// Phase draft 39815ba324ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiUnderling
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[
            Modification::ModifyPt(2, 1),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
