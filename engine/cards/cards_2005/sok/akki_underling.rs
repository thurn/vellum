// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Underling {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! As long as you have seven or more cards in hand, this creature gets +2/+1 and has first strike.
// End of the generated card header.
// Provisional (unread 39815ba324ae, rulings, ui): `just set debt` says what is left to settle.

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
