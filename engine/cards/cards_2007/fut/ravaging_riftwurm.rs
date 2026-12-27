// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravaging Riftwurm {1}{G}{G}
//! Creature — Wurm, 6/6
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep,
//! remove a time counter from it. When the last is removed, sacrifice it.)
//! If this creature was kicked, it enters with three additional time counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagingRiftwurm
    .abilities(&[
        Ability::vanishing(2),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Time,
            &Amount::Fixed(3),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .wordings(&[Wording::of(3).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
