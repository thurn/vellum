// Generated from the card store by `just card header`: notes go below the end marker.
//! Cateran Kidnappers {2}{B}{B}
//! Creature — Human Mercenary, 4/2
//!
//! {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 6fcb5beb1bcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CateranKidnappers
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(3)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
