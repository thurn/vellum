// Generated from the card store by `just card header`: notes go below the end marker.
//! Chance-Met Elves {2}{G}
//! Creature — Elf Warrior, 3/2
//!
//! Whenever you scry, put a +1/+1 counter on this creature. This ability triggers only once each
//! turn.
// End of the generated card header.
// Provisional (unread fe7ea0a5b007, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChanceMetElves
    .abilities(&[Ability::triggered(&Trigger::scries(Players::You))
        .triggers_once_each_turn()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
