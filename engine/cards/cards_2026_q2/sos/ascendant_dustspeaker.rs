// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascendant Dustspeaker {4}{W}
//! Creature — Orc Cleric, 3/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on another target creature you control.
//! At the beginning of combat on your turn, exile up to one target card from a graveyard.
// End of the generated card header.
// Phase draft 09fd29c5231a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendantDustspeaker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile(target())),
    ])
    .card();
