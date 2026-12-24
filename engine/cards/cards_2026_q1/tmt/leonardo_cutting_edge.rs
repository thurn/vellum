// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo, Cutting Edge {1}{W}
//! Legendary Creature — Mutant Ninja Turtle, 1/1
//!
//! Sneak {W} (You may cast this spell for {W} if you also return an unblocked attacker you control
//! to hand during the declare blockers step. He enters tapped and attacking.)
//! Lifelink
//! Whenever you gain life, put a +1/+1 counter on Leonardo.
// End of the generated card header.
// Phase draft a3c9288d7800: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeonardoCuttingEdge
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{W}"))])
    .card();
