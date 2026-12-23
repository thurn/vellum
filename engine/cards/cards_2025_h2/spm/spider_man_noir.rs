// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man Noir {4}{B}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Menace
//! Whenever a creature you control attacks alone, put a +1/+1 counter on it. Then surveil X, where
//! X is the number of counters on it. (Look at the top X cards of your library, then put any number
//! of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManNoir
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::attacks_alone(
        vellum_card::Subject::A(creature_you_control()),
        Players::You,
    ))
    .effect(&sequence(&[
        add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
        Effect::Surveil {
            player: Players::You,
            count: Amount::AllCounters(&Objects::TriggeredOn),
        },
    ]))])
    .card();
