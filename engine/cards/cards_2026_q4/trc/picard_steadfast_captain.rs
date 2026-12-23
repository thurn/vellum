// Generated from the card store by `just card header`: notes go below the end marker.
//! Picard, Steadfast Captain {4}{W}{W}
//! Legendary Creature — Human Officer, 4/4
//!
//! Whenever Picard enters or attacks, put two +1/+1 counters on another target creature you
//! control.
// End of the generated card header.
// Phase draft c0248a80c8df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_counters(target(), CounterKind::PlusOne, 2);

pub static CARD: CardDef = Printed::PicardSteadfastCaptain
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
