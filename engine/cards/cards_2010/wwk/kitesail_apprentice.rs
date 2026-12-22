// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Apprentice {W}
//! Creature — Kor Soldier, 1/1
//!
//! As long as this creature is equipped, it gets +1/+1 and has flying.
// End of the generated card header.
// Phase draft 7cc9ab8b23b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
