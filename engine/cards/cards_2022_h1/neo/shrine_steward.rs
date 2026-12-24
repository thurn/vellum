// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine Steward {5}
//! Artifact Creature — Construct, 3/2
//!
//! When this creature enters, you may search your library for an Aura or Shrine card, reveal it,
//! put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 4b52c899a0ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShrineSteward
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Shrine),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
