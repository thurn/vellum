// Generated from the card store by `just card header`: notes go below the end marker.
//! Lichenthrope {3}{G}{G}
//! Creature — Plant Fungus, 5/5
//!
//! If damage would be dealt to this creature, put that many -1/-1 counters on it instead.
//! At the beginning of your upkeep, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lichenthrope
    .abilities(&[
        Ability::replacing(&Replacement::damage_as_counters(
            &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(this())),
                combat: None,
            },
            CounterKind::MinusOne,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
