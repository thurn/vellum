// Generated from the card store by `just card header`: notes go below the end marker.
//! Captivating Unicorn {4}{W}
//! Creature — Unicorn, 4/4
//!
//! Constellation — Whenever an enchantment you control enters, tap target creature an opponent
//! controls.
// End of the generated card header.
// Phase draft 24f366a35936: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CaptivatingUnicorn
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
