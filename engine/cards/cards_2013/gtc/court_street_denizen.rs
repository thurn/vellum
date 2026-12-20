// Generated from the card store by `just card header`: notes go below the end marker.
//! Court Street Denizen {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever another white creature you control enters, tap target creature an opponent controls.
// End of the generated card header.
// Phase draft d50b707f41f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::WHITE),
    ])),
);

pub static CARD: CardDef = Printed::CourtStreetDenizen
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
