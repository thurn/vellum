// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Bishop, Man in Black {2}{W}
//! Legendary Creature — Human Soldier, 1/2
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on each of up to two target
//! creatures.
// End of the generated card header.
// Provisional (unread a1f4ac73cfb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentBishopManInBlack
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
