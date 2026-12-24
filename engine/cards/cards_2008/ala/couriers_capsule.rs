// Generated from the card store by `just card header`: notes go below the end marker.
//! Courier's Capsule {1}{U}
//! Artifact
//!
//! {1}{U}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread ce5664273d5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouriersCapsule
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&draw(you(), 2))])
    .card();
