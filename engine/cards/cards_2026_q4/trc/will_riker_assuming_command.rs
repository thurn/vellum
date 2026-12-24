// Generated from the card store by `just card header`: notes go below the end marker.
//! Will Riker, Assuming Command {4}{W}
//! Legendary Creature — Human Officer, 4/5
//!
//! When Will Riker enters, put a +1/+1 counter on another target creature you control.
// End of the generated card header.
// Provisional (unread 5a2644da10c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillRikerAssumingCommand
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
