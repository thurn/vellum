// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Poacher {2}{G}{G}
//! Creature — Human Rebel, 2/2
//!
//! {3}, {T}: Search your library for an Elf permanent card, put it onto the battlefield, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 20650c9149e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudPoacher
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Subtype(Subtype::Elf),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
