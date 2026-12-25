// Generated from the card store by `just card header`: notes go below the end marker.
//! Afiya Grove {1}{G}
//! Enchantment
//!
//! This enchantment enters with three +1/+1 counters on it.
//! At the beginning of your upkeep, move a +1/+1 counter from this enchantment onto target
//! creature.
//! When this enchantment has no +1/+1 counters on it, sacrifice it.
// End of the generated card header.
// Provisional (unread 809bd83836db, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AfiyaGrove
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&move_counter(CounterKind::PlusOne, this(), target())),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();
