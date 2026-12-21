// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Architect {3}{W}
//! Creature — Human Artificer, 2/3
//!
//! Whenever an artifact you control enters, target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 068abf2b22e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThopterArchitect
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
