// Generated from the card store by `just card header`: notes go below the end marker.
//! Aron, Benalia's Ruin {W}{W}{B}
//! Legendary Creature — Phyrexian Human, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {W}{B}, {T}, Sacrifice another creature: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft 3c725867d640: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AronBenaliasRuin
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
