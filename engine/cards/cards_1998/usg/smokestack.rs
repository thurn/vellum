// Generated from the card store by `just card header`: notes go below the end marker.
//! Smokestack {4}
//! Artifact
//!
//! At the beginning of your upkeep, you may put a soot counter on this artifact.
//! At the beginning of each player's upkeep, that player sacrifices a permanent of their choice for
//! each soot counter on this artifact.
// End of the generated card header.
// Provisional (unread a52439948f8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smokestack
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Soot, 1))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::SacrificeChosen {
                player: that_player(),
                filter: Filter::Any,
                count: Amount::Counters(Objects::This, CounterKind::Soot),
                distinct_types: Types::NONE,
                other: false,
            },
        ),
    ])
    .card();
