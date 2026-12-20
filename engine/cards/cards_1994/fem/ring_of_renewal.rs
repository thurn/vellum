// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Renewal {5}
//! Artifact
//!
//! {5}, {T}: Discard a card at random, then draw two cards.
// End of the generated card header.
// Phase draft ff478dd7e2c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfRenewal
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&sequence(&[
            discard_at_random(you(), Amount::Fixed(1)),
            draw(you(), 2),
        ])),
    ])
    .card();
