// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Phil Coulson {1}{W}
//! Legendary Creature — Human Spy Hero, 2/2
//!
//! Vigilance
//! {T}: Put a +1/+1 counter on each other Hero you control.
// End of the generated card header.
// Phase draft 4bef734cf99a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentPhilCoulson
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP).effect(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Hero),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
