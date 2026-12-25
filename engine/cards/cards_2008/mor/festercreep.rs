// Generated from the card store by `just card header`: notes go below the end marker.
//! Festercreep {1}{B}
//! Creature — Elemental, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! {1}{B}, Remove a +1/+1 counter from this creature: All other creatures get -1/-1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 37449bc65f59, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Festercreep
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&modify(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
