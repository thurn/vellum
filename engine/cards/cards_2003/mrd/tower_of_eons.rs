// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Eons {4}
//! Artifact
//!
//! {8}, {T}: You gain 10 life.
// End of the generated card header.
// Provisional (unread f8c2462cb998, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfEons
    .abilities(&[
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP])).effect(&gain_life(you(), 10))
    ])
    .card();
