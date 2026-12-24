// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Entanglers {4}{W}
//! Creature — Kor Soldier Ally, 3/4
//!
//! Rally — Whenever this creature or another Ally you control enters, tap target creature an
//! opponent controls.
// End of the generated card header.
// Phase draft 5dbc2dc49e90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KorEntanglers
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
