// Generated from the card store by `just card header`: notes go below the end marker.
//! Cateran Persuader {B}{B}
//! Creature — Human Mercenary, 2/1
//!
//! {1}, {T}: Search your library for a Mercenary permanent card with mana value 1 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread d30b06192456, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CateranPersuader
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(1)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
