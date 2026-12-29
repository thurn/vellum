// Generated from the card store by `just card header`: notes go below the end marker.
//! Panther Habit {4}
//! Artifact — Equipment
//!
//! If equipped creature would be dealt damage, prevent that damage and put that many +1/+1 counters
//! on it.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PantherHabit
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_for_counters_on_damaged(
            &DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                ..DamageMatch::ANY
            },
            CounterKind::PlusOne,
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();
