// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Chaos {2}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, flip a coin. If you lose the flip, sacrifice this enchantment.
//! Whenever a player casts a spell, that player flips a coin. If they lose the flip, counter that
//! spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarChaos
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_lose_the_flip(), &sacrifice(this())),
        ])),
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any)).effect(&sequence(&[
            flip_coin(that_player()),
            if_then(if_you_lose_the_flip(), &counter(Objects::TriggeredOn)),
        ])),
    ])
    .card();
