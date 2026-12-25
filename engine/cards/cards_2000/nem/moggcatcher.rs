// Generated from the card store by `just card header`: notes go below the end marker.
//! Moggcatcher {2}{R}{R}
//! Creature — Human Mercenary, 2/2
//!
//! {3}, {T}: Search your library for a Goblin permanent card, put it onto the battlefield, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 2fd85cce4df2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moggcatcher
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Subtype(Subtype::Goblin),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
