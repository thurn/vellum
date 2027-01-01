// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepglow Skate {4}{U}
//! Creature — Fish, 3/3
//!
//! When this creature enters, double the number of each kind of counter on any number of target
//! permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepglowSkate
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[]),
        ))
        .effect(&Effect::Counters(CounterEffect::DoubleCounters {
            objects: target(),
            kind: None,
        }))])
    .card();
