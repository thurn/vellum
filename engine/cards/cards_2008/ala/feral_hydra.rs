// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Hydra {X}{G}
//! Creature — Hydra Beast, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! {3}: Put a +1/+1 counter on this creature. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .any_player(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
