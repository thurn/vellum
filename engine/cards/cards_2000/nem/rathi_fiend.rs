// Generated from the card store by `just card header`: notes go below the end marker.
//! Rathi Fiend {3}{B}
//! Creature — Phyrexian Horror Mercenary, 2/2
//!
//! When this creature enters, each player loses 3 life.
//! {3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 67119fd4320f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RathiFiend
    .abilities(&[
        when_enters(&lose_life(each_player(), 3)),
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
