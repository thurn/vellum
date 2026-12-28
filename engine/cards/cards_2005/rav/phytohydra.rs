// Generated from the card store by `just card header`: notes go below the end marker.
//! Phytohydra {2}{G}{W}{W}
//! Creature — Plant Hydra, 1/1
//!
//! If damage would be dealt to this creature, put that many +1/+1 counters on it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Phytohydra
    .abilities(&[Ability::replacing(&Replacement::damage_as_counters(
        &DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(this())),
            combat: None,
        },
        CounterKind::PlusOne,
    ))])
    .card();
