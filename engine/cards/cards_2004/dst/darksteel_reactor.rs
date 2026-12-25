// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Reactor {4}
//! Artifact
//!
//! Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! At the beginning of your upkeep, you may put a charge counter on this artifact.
//! When this artifact has twenty or more charge counters on it, you win the game.
// End of the generated card header.
// Provisional (unread a4ffe65410a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelReactor
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Charge, 1))),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Charge),
            Comparison::AtLeast,
            Amount::Fixed(20),
        )))
        .effect(&win_game(you())),
    ])
    .card();
