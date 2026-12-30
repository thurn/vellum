// Generated from the card store by `just card header`: notes go below the end marker.
//! Remembrance {3}{W}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, you may search your library for a card with the
//! same name as that creature, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::Remembrance
    .abilities(&[Ability::triggered(&DIES).effect(&may(
        you(),
        &search(
            you(),
            Filter::SameNameAs(&Objects::TriggeredOn),
            Found::RevealToHand,
        ),
    ))])
    .card();
