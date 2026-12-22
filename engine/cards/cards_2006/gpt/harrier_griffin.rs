// Generated from the card store by `just card header`: notes go below the end marker.
//! Harrier Griffin {5}{W}
//! Creature — Griffin, 3/3
//!
//! Flying
//! At the beginning of your upkeep, tap target creature.
// End of the generated card header.
// Phase draft 171a47ba21c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarrierGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
