// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Fortunes {4}
//! Artifact
//!
//! {8}, {T}: Draw four cards.
// End of the generated card header.
// Provisional (unread bd18d4173f2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfFortunes
    .abilities(&[
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP])).effect(&draw(you(), 4))
    ])
    .card();
