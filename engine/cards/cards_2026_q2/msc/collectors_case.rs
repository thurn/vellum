// Generated from the card store by `just card header`: notes go below the end marker.
//! Collector's Case {1}{U}
//! Artifact
//!
//! When this artifact enters, tap up to one target creature and put two stun counters on it. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
//! {3}{U}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft bfedecb6e46d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectorsCase
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 2),
            ])),
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
