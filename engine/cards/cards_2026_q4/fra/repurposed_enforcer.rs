// Generated from the card store by `just card header`: notes go below the end marker.
//! Repurposed Enforcer {1}{W}
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature attacks, empower Jace X, where X is the number of creatures you control.
//! (Put that many loyalty counters on a Jace token you control. If you don't control one, first
//! create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepurposedEnforcer
    .abilities(&[whenever_attacks(&Effect::Keyword(
        &KeywordEffect::EmpowerJace(Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ))])
    .card()
    .creating(&[&JACE_TOKEN]);
