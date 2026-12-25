// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Lieutenant {1}{W}
//! Creature — Human Rebel, 1/2
//!
//! {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 37081d82989d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianLieutenant
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(3)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
