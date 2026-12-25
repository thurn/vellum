// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Tortoise {1}{U}
//! Creature — Turtle, 1/1
//!
//! This creature gets +0/+3 as long as it's untapped.
// End of the generated card header.
// Provisional (unread 86fe7769124f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantTortoise
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::ModifyPt(0, 3)],
    })])
    .card();
