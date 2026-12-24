// Generated from the card store by `just card header`: notes go below the end marker.
//! Syndicate Liquidators {4}{G}
//! Creature — Orion Pirate, 4/4
//!
//! Trample
//! Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you
//! control.
// End of the generated card header.
// Provisional (unread c446b4ac58dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SyndicateLiquidators
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 2))])
    .card();
