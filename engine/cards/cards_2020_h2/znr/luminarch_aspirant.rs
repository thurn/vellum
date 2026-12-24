// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminarch Aspirant {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 83bd2e3f2297, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuminarchAspirant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
