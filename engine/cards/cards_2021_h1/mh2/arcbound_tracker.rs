// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Tracker {2}{R}
//! Artifact Creature — Dog, 0/0
//!
//! Menace
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
//! Whenever you cast a spell other than your first spell each turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundTracker
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::modular(2),
        Ability::modular_dies(),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::Compare(
                Amount::SpellsCast(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
