// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Flute {5}
//! Artifact
//!
//! {X}, {T}: Search your library for a creature card with mana value X or less, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 8ca3734d61a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitanulFlute
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
            Found::RevealToHand,
        )),
    ])
    .card();
