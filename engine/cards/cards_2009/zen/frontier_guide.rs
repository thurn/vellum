// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Guide {1}{G}
//! Creature — Elf Scout, 1/1
//!
//! {3}{G}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread d77665a0f8df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierGuide
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
