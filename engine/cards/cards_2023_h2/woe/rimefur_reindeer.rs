// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimefur Reindeer {3}{W}
//! Creature — Elk, 3/4
//!
//! Whenever an enchantment you control enters, tap target creature an opponent controls.
// End of the generated card header.
// Phase draft a47a19aeb359: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RimefurReindeer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
