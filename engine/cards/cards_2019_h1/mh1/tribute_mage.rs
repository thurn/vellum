// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribute Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may search your library for an artifact card with mana value 2,
//! reveal that card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread e48aa8d0fc69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TributeMage
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_is(2)]),
            Found::RevealToHand,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
