// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikaeus, the Lunarch {X}{W}
//! Legendary Creature — Human Cleric, 0/0
//!
//! Mikaeus enters with X +1/+1 counters on it.
//! {T}: Put a +1/+1 counter on Mikaeus.
//! {T}, Remove a +1/+1 counter from Mikaeus: Put a +1/+1 counter on each other creature you
//! control.
// End of the generated card header.
// Provisional (unread 2ed5b9570f1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MikaeusTheLunarch
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::PlusOne),
        ]))
        .effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
