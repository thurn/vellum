// Generated from the card store by `just card header`: notes go below the end marker.
//! Cateran Enforcer {3}{B}{B}
//! Creature — Horror Mercenary, 4/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! {4}, {T}: Search your library for a Mercenary permanent card with mana value 4 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 23471a343cf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CateranEnforcer
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(4)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
