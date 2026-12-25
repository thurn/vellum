// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Sergeant {W}
//! Creature — Human Rebel, 1/1
//!
//! {3}, {T}: Search your library for a Rebel permanent card with mana value 2 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 31969bb9b3b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianSergeant
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(2)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
