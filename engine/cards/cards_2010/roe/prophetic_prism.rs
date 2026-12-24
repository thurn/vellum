// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophetic Prism {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 1edfedb5c20b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PropheticPrism
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
