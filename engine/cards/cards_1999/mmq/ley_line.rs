// Generated from the card store by `just card header`: notes go below the end marker.
//! Ley Line {3}{G}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player may put a +1/+1 counter on target creature
//! of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeyLine
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::creature().chosen_by_carried_player())
            .effect(&may(
                that_player(),
                &add_counters(target(), CounterKind::PlusOne, 1),
            )),
    ])
    .card();
