// Generated from the card store by `just card header`: notes go below the end marker.
//! Courier's Capsule {1}{U}
//! Artifact
//!
//! {1}{U}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Phase draft ce5664273d5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouriersCapsule
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&draw(you(), 2))])
    .card();
