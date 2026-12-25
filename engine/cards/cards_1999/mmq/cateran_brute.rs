// Generated from the card store by `just card header`: notes go below the end marker.
//! Cateran Brute {2}{B}
//! Creature — Horror Mercenary, 2/2
//!
//! {2}, {T}: Search your library for a Mercenary permanent card with mana value 2 or less, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread ff1a97a02fef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CateranBrute
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Mercenary), mana_value_at_most(2)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
