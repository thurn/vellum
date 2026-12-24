// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Ragebeast {5}{R}{G}
//! Creature — Beast, 6/6
//!
//! Whenever this creature or another creature you control enters, that creature fights target
//! creature an opponent controls.
// End of the generated card header.
// Provisional (unread b930b10efd92, rulings, ui): `just set debt` says what is left to settle.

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
