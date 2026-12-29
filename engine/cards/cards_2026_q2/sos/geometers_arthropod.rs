// Generated from the card store by `just card header`: notes go below the end marker.
//! Geometer's Arthropod {G}{U}
//! Creature — Fractal Crab, 1/4
//!
//! Whenever you cast a spell with {X} in its mana cost, look at the top X cards of your library.
//! Put one of them into your hand and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeometersArthropod
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, Filter::ManaCostHasX) }).effect(
            &dig_looking(
                you(),
                Amount::TriggeringX,
                taken_into_hand(1),
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ),
    ])
    .card();
