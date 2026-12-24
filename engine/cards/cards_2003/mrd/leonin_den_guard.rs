// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Den-Guard {1}{W}
//! Creature — Cat Soldier, 1/3
//!
//! As long as this creature is equipped, it gets +1/+1 and has vigilance.
// End of the generated card header.
// Provisional (unread c1f0bbb1eb86, rulings, ui): `just set debt` says what is left to settle.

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
