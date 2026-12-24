// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanglebloom {1}
//! Artifact
//!
//! {1}, {T}: You gain 1 life.
// End of the generated card header.
// Provisional (unread 2b188916857e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tanglebloom
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&gain_life(you(), 1))
    ])
    .card();
