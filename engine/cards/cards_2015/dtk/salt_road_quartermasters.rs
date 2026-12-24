// Generated from the card store by `just card header`: notes go below the end marker.
//! Salt Road Quartermasters {2}{G}
//! Creature — Human Soldier, 1/1
//!
//! This creature enters with two +1/+1 counters on it.
//! {2}{G}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 5ee69901bc50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltRoadQuartermasters
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
