// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass Secretary {3}
//! Artifact Creature — Construct, 2/1
//!
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread 38faa044350b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrassSecretary
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
