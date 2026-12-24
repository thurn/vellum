// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Glaivemaster {W}
//! Creature — Human Soldier, 1/1
//!
//! As long as this creature is equipped, it gets +1/+1 and has first strike.
// End of the generated card header.
// Provisional (unread b2c01599b7a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokGlaivemaster
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
