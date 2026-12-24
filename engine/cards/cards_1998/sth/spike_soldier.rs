// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Soldier {2}{G}{G}
//! Creature — Spike Soldier, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
//! Remove a +1/+1 counter from this creature: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 834e1e6a1114, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikeSoldier
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
