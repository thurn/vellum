// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Devourer {6}
//! Artifact Creature — Phyrexian Construct, 1/1
//!
//! When this creature's power is 7 or greater, sacrifice it.
//! Exile the top card of your library: Put X +1/+1 counters on this creature, where X is the exiled
//! card's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDevourer
    .abilities(&[
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Power(this()),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )))
        .effect(&sacrifice(this())),
        Ability::activated(Cost::of_parts(&[CostPart::ExileTop(1)])).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::ManaValue(Objects::Paid(CostAction::Exile)),
        }),
    ])
    .card();
