// Generated from the card store by `just card header`: notes go below the end marker.
//! Pantlaza, Sun-Favored {2}{R}{G}{W}
//! Legendary Creature — Dinosaur, 4/4
//!
//! Whenever Pantlaza or another Dinosaur you control enters, you may discover X, where X is that
//! creature's toughness. Do this only once each turn. (Exile cards from the top of your library
//! until you exile a nonland card with that mana value or less. Cast it without paying its mana
//! cost or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DINOSAURS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Dinosaur),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::PantlazaSunFavored
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::ThisOr(DINOSAURS),
            )
        },
    )
    .effect(&may(
        you(),
        &discover(Amount::Toughness(Objects::TriggeredOn)),
    ))
    .do_only_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
