// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavy Infantry {4}{W}
//! Creature — Human Soldier, 3/4
//!
//! When this creature enters, tap target creature an opponent controls.
// End of the generated card header.
// Phase draft b7a06afbfb45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeavyInfantry
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
