// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Scorpion {4}
//! Artifact Creature — Scorpion, 3/1
//!
//! Whenever this creature or another artifact creature dies, you may untap target artifact.
// End of the generated card header.
// Provisional (unread 40a96a8e17b5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ])),
);

pub static CARD: CardDef = Printed::DrossScorpion
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &Effect::Untap(target())))])
    .card();
