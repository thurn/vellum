// Generated from the card store by `just card header`: notes go below the end marker.
//! Seahunter {2}{U}{U}
//! Creature — Human Mercenary, 2/2
//!
//! {3}, {T}: Search your library for a Merfolk permanent card, put it onto the battlefield, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 7072e6f5c695, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Seahunter
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Subtype(Subtype::Merfolk),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
