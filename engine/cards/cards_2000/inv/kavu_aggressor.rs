// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Aggressor {2}{R}
//! Creature — Kavu, 3/2
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! This creature can't block.
//! If this creature was kicked, it enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 9c9797064824, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuAggressor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
