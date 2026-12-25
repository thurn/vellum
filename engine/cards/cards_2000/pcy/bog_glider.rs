// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Glider {2}{B}
//! Creature — Human Mercenary, 1/1
//!
//! Flying
//! {T}, Sacrifice a land: Search your library for a Mercenary permanent card with mana value 2 or
//! less, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 439719ff5d62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::LAND)),
    ]))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::PERMANENT),
            Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(2)]),
        ]),
        Found::OntoBattlefield,
    ))])
    .card();
