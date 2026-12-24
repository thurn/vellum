// Generated from the card store by `just card header`: notes go below the end marker.
//! Oneirophage {3}{U}
//! Creature — Squid Illusion, 1/2
//!
//! Flying
//! Whenever you draw a card, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 3abd04a1ba5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oneirophage
    .keywords(Keywords::FLYING)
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
