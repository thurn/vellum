// Generated from the card store by `just card header`: notes go below the end marker.
//! Persuasive Interrogators {4}{B}{B}
//! Creature — Gorgon Detective, 5/6
//!
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Clue, target opponent gets two poison counters. (A player with ten or
//! more poison counters loses the game.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::Subject;

const YOU_SACRIFICE_A_CLUE: Trigger =
    Trigger::sacrifices(Players::You, Subject::A(Filter::Subtype(Subtype::Clue)));

pub static CARD: CardDef = Printed::PersuasiveInterrogators
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(&YOU_SACRIFICE_A_CLUE)
            .target(&TargetSpec::opponent())
            .effect(&add_player_counters(
                target_player(),
                CounterKind::Poison,
                2,
            )),
    ])
    .card()
    .creating(&[&CLUE]);
