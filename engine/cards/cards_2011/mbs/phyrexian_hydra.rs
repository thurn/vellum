// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Hydra {3}{G}{G}
//! Creature — Phyrexian Hydra, 7/7
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! If damage would be dealt to this creature, prevent that damage. Put a -1/-1 counter on this
//! creature for each 1 damage prevented this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianHydra
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::replacing(
        &Replacement::prevents_damage_for_counters(CounterKind::MinusOne),
    )])
    .card();
