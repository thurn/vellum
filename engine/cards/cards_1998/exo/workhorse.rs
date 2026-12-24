// Generated from the card store by `just card header`: notes go below the end marker.
//! Workhorse {6}
//! Artifact Creature — Horse, 0/0
//!
//! This creature enters with four +1/+1 counters on it.
//! Remove a +1/+1 counter from this creature: Add {C}.
// End of the generated card header.
// Provisional (unread cb2eb910f10c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Workhorse
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]),
            ManaSet::one(ManaColor::Colorless),
        ),
    ])
    .card();
