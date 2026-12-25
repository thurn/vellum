// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Overseer {2}
//! Artifact Creature — Construct, 1/1
//!
//! {T}: Put a +1/+1 counter on each artifact creature you control.
// End of the generated card header.
// Provisional (unread cc351cb5e543, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelOverseer
    .abilities(&[Ability::activated(Cost::TAP).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
