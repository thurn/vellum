// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Symmetrist {2}{G}{G}
//! Creature — Rhino Druid, 4/4
//!
//! Reach
//! Whenever a creature you control with power equal to its toughness attacks, it gains trample
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SYMMETRICAL: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::OwnPower),
    ])),
);

pub static CARD: CardDef = Printed::MasterSymmetrist
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&SYMMETRICAL).effect(&modify(
        that_card(),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ))])
    .card();
