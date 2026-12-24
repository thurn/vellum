// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkhide Troll {G}{G}
//! Creature — Troll, 2/2
//!
//! This creature enters with a +1/+1 counter on it.
//! {1}, Remove a +1/+1 counter from this creature: This creature gains hexproof until end of turn.
//! (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 131f149f3bbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkhideTroll
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
