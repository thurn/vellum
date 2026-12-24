// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Handservant {G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever a player casts a Giant spell, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread fcda57617cd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHandservant
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Subtype(Subtype::Giant),
    ))
    .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
