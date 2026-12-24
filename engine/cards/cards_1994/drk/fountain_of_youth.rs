// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountain of Youth {0}
//! Artifact
//!
//! {2}, {T}: You gain 1 life.
// End of the generated card header.
// Provisional (unread ed47ca29011b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FountainOfYouth
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&gain_life(you(), 1))
    ])
    .card();
