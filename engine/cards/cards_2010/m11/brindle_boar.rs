// Generated from the card store by `just card header`: notes go below the end marker.
//! Brindle Boar {2}{G}
//! Creature — Boar, 2/2
//!
//! Sacrifice this creature: You gain 4 life.
// End of the generated card header.
// Provisional (unread 3d0c82f2ec2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrindleBoar
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&gain_life(you(), 4))
    ])
    .card();
