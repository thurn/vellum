// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorescale Coatl {1}{G}{U}
//! Creature — Snake, 2/2
//!
//! Whenever you draw a card, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 51451206633d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LorescaleCoatl
    .abilities(
        &[
            Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
