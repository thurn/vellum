// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Gorger {3}{R}
//! Creature — Gremlin, 2/2
//!
//! Trample
//! Whenever you get one or more {E} (energy counters), this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialGorger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::gets_counters(Players::You, CounterKind::Energy)).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
