// Generated from the card store by `just card header`: notes go below the end marker.
//! Will Riker, Assuming Command {4}{W}
//! Legendary Creature — Human Officer, 4/5
//!
//! When Will Riker enters, put a +1/+1 counter on another target creature you control.
// End of the generated card header.
// Phase draft 5a2644da10c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
