// Generated from the card store by `just card header`: notes go below the end marker.
//! Kurgadon {4}{G}
//! Creature — Beast, 3/3
//!
//! Whenever you cast a creature spell with mana value 6 or greater, put three +1/+1 counters on
//! this creature.
// End of the generated card header.
// Provisional (unread b321b675b7ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(6)]) },
);

pub static CARD: CardDef = Printed::Kurgadon
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        3,
    ))])
    .card();
