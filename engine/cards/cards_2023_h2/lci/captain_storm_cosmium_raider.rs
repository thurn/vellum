// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Storm, Cosmium Raider {U}{R}
//! Legendary Creature — Human Pirate, 2/2
//!
//! Whenever an artifact you control enters, put a +1/+1 counter on target Pirate you control.
// End of the generated card header.
// Phase draft aa1bec880ec4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CaptainStormCosmiumRaider
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Pirate),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
