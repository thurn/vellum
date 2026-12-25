// Generated from the card store by `just card header`: notes go below the end marker.
//! Cateran Slaver {4}{B}{B}
//! Creature — Horror Mercenary, 5/5
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {5}, {T}: Search your library for a Mercenary permanent card with mana value 5 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread f7d664cf122d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CateranSlaver
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(5)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
