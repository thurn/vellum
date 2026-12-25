// Generated from the card store by `just card header`: notes go below the end marker.
//! Amrou Scout {1}{W}
//! Creature — Kithkin Rebel Scout, 2/1
//!
//! {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 4fbbc913d0a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmrouScout
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most(3)]),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
