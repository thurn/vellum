// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Dreadknight {3}{B}{B}
//! Creature — Vampire Knight, 3/3
//!
//! Flying
//! {2}{B}, Discard a card: Put two +1/+1 counters on this creature.
// End of the generated card header.
// Phase draft bcc2fd8371e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovDreadknight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
