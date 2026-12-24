// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Renewal {5}
//! Artifact
//!
//! {5}, {T}: Discard a card at random, then draw two cards.
// End of the generated card header.
// Provisional (unread ff478dd7e2c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfRenewal
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&sequence(&[
            discard_at_random(you(), Amount::Fixed(1)),
            draw(you(), 2),
        ])),
    ])
    .card();
