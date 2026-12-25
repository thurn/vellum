// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumengrid Sentinel {2}{U}
//! Creature — Human Wizard, 1/2
//!
//! Flying
//! Whenever an artifact you control enters, you may tap target permanent.
// End of the generated card header.
// Provisional (unread e9105a5d29df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LumengridSentinel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
