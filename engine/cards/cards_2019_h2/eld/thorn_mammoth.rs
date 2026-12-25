// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn Mammoth {5}{G}{G}
//! Creature — Elephant, 6/6
//!
//! Trample
//! Whenever this creature or another creature you control enters, this creature fights up to one
//! target creature you don't control.
// End of the generated card header.
// Provisional (unread 40a3ce7297d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThornMammoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&fight(this(), target()))])
    .card();
