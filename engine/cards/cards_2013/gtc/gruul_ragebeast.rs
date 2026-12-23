// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Ragebeast {5}{R}{G}
//! Creature — Beast, 6/6
//!
//! Whenever this creature or another creature you control enters, that creature fights target
//! creature an opponent controls.
// End of the generated card header.
// Phase draft b930b10efd92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GruulRagebeast
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&fight(that_card(), target()))])
    .card();
