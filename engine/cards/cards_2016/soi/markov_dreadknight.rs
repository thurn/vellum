// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Dreadknight {3}{B}{B}
//! Creature — Vampire Knight, 3/3
//!
//! Flying
//! {2}{B}, Discard a card: Put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread bcc2fd8371e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovDreadknight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
