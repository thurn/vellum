// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Raptors {4}{W}
//! Creature — Bird Soldier, 3/3
//!
//! Flying
//! As long as this creature is untapped, it gets +0/+2.
// End of the generated card header.
// Provisional (unread 40d4fa358872, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastleRaptors
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
