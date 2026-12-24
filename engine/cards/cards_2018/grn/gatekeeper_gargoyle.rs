// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatekeeper Gargoyle {6}
//! Artifact Creature — Gargoyle, 3/3
//!
//! Flying
//! This creature enters with a +1/+1 counter on it for each Gate you control.
// End of the generated card header.
// Phase draft 494f7e92f79d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatekeeperGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Gate),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .card();
