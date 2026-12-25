// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Captain {1}{W}{W}
//! Creature — Human Rebel, 2/2
//!
//! First strike
//! {5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread cef169877d8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianCaptain
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(4)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
