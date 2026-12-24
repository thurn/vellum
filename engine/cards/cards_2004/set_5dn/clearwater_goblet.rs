// Generated from the card store by `just card header`: notes go below the end marker.
//! Clearwater Goblet {5}
//! Artifact
//!
//! Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast
//! it.)
//! At the beginning of your upkeep, you may gain life equal to the number of charge counters on
//! this artifact.
// End of the generated card header.
// Provisional (unread 8ebc6659d981, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClearwaterGoblet
    .abilities(&[
        Ability::sunburst(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &Effect::GainLife {
                player: you(),
                amount: Amount::Counters(Objects::This, CounterKind::Charge),
            },
        )),
    ])
    .card();
