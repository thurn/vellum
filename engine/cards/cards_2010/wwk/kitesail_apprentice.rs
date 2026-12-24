// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Apprentice {W}
//! Creature — Kor Soldier, 1/1
//!
//! As long as this creature is equipped, it gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread 7cc9ab8b23b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitesailApprentice
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
