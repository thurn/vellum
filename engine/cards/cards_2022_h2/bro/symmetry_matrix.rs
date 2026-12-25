// Generated from the card store by `just card header`: notes go below the end marker.
//! Symmetry Matrix {4}
//! Artifact
//!
//! Whenever a creature you control with power equal to its toughness enters, you may pay {1}. If
//! you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SYMMETRICAL: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::OwnPower),
    ])),
);

pub static CARD: CardDef = Printed::SymmetryMatrix
    .abilities(&[Ability::triggered(&SYMMETRICAL).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
