// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkhide Troll {G}{G}
//! Creature — Troll, 2/2
//!
//! This creature enters with a +1/+1 counter on it.
//! {1}, Remove a +1/+1 counter from this creature: This creature gains hexproof until end of turn.
//! (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Phase draft 131f149f3bbb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
