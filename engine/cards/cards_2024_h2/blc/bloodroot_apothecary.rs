// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodroot Apothecary {2}{G}
//! Creature — Squirrel Druid, 3/3
//!
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters. A player
//! with ten or more poison counters loses the game.)
//! When this creature enters, you and target opponent each create a Treasure token.
//! Whenever an opponent sacrifices a noncreature token, that player gets two poison counters.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::BloodrootApothecary
    .abilities(&[
        Ability::toxic(2),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(
                Players::YouAndTarget(SpecIx::new(0)),
                &TREASURE,
                1,
            )),
        Ability::triggered(&Trigger::sacrifices(
            Players::EachOpponent,
            Subject::A(Filter::All(&[Filter::Token, noncreature()])),
        ))
        .effect(&add_player_counters(
            Players::ControllerOf(Objects::TriggeredOn),
            CounterKind::Poison,
            2,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
