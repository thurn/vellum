// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathmask Nezumi {2}{B}
//! Creature — Rat Shaman, 2/2
//!
//! As long as you have seven or more cards in hand, this creature gets +2/+1 and has fear. (It
//! can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Phase draft 262508603329: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathmaskNezumi
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[
            Modification::ModifyPt(2, 1),
            Modification::AddKeywords(Keywords::FEAR),
        ],
    })])
    .card();
