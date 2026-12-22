// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Den-Guard {1}{W}
//! Creature — Cat Soldier, 1/3
//!
//! As long as this creature is equipped, it gets +1/+1 and has vigilance.
// End of the generated card header.
// Phase draft c1f0bbb1eb86: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninDenGuard
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
