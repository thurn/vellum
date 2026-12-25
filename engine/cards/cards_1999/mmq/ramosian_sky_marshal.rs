// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Sky Marshal {3}{W}{W}
//! Creature — Human Rebel, 3/3
//!
//! Flying
//! {7}, {T}: Search your library for a Rebel permanent card with mana value 6 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 81355cd5d063, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianSkyMarshal
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(6)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
