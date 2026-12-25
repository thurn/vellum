// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawtooth Thresher {6}
//! Artifact Creature — Construct, 1/1
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! Remove two +1/+1 counters from this creature: It gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 70977fdbb20e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SawtoothThresher
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::PlusOne,
            2,
        )]))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
