// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Sentinel {3}
//! Artifact Creature — Gargoyle, 2/3
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Flying, defender
//! If this creature was kicked, it enters with two +1/+1 counters on it.
//! As long as this creature has a +1/+1 counter on it, it can attack as though it didn't have
//! defender.
// End of the generated card header.
// Provisional (unread c8ee7151df31, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyclaveSentinel
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It), (3, Reference::It)]),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
