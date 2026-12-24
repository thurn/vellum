// Generated from the card store by `just card header`: notes go below the end marker.
//! Gyre Sage {1}{G}
//! Creature — Elf Druid, 1/2
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! {T}: Add {G} for each +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 71398cfa8874, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GyreSage
    .abilities(&[
        Ability::evolve(),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Counters(Objects::This, CounterKind::PlusOne),
            )],
        ),
    ])
    .card();
