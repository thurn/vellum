// Generated from the card store by `just card header`: notes go below the end marker.
//! Nebelgast Herald {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flash
//! Flying
//! Whenever this creature or another Spirit you control enters, tap target creature an opponent
//! controls.
// End of the generated card header.
// Phase draft 252f70431c52: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NebelgastHerald
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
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
