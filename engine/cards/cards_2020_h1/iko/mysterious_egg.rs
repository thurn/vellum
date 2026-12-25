// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterious Egg {1}
//! Creature — Egg, 0/2
//!
//! Whenever this creature mutates, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 1ba9990fa739, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysteriousEgg
    .abilities(
        &[Ability::triggered(&Trigger::MUTATES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        ))],
    )
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
