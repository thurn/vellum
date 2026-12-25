// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Kincaller {2}{G}
//! Creature — Dinosaur, 3/3
//!
//! When this creature enters, you may reveal a Dinosaur card from your hand. If you do or if you
//! control another Dinosaur, you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_DINOSAURS: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Dinosaur),
    yours(),
])));

/// "You may reveal a Dinosaur card from your hand. If you do or if you control another Dinosaur,
/// you gain 3 life."
const REVEAL: Effect = sequence(&[
    may_choose_hidden(
        you(),
        cards_in(
            Zone::Hand,
            &Players::You,
            Filter::Subtype(Subtype::Dinosaur),
        ),
        Prompt::new(Purpose::Choose).most(1),
    ),
    reveal(those()),
    if_then(
        Condition::Any(&[Condition::Did, exists(&OTHER_DINOSAURS)]),
        &gain_life(you(), 3),
    ),
]);

pub static CARD: CardDef = Printed::ArmoredKincaller
    .abilities(&[when_enters(&REVEAL)])
    .card();
