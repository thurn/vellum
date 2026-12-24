// Generated from the card store by `just card header`: notes go below the end marker.
//! Kapsho Kitefins {4}{U}{U}
//! Creature — Fish, 3/3
//!
//! Flying
//! Whenever this creature or another creature you control enters, tap target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (unread 95ac9ab7c763, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KapshoKitefins
    .keywords(Keywords::FLYING)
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
