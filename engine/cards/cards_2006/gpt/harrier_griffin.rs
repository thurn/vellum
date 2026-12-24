// Generated from the card store by `just card header`: notes go below the end marker.
//! Harrier Griffin {5}{W}
//! Creature — Griffin, 3/3
//!
//! Flying
//! At the beginning of your upkeep, tap target creature.
// End of the generated card header.
// Provisional (unread 171a47ba21c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarrierGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
