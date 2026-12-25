// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Figment {1}{U}
//! Creature — Illusion, 1/1
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! If this creature was kicked, it enters with two +1/+1 counters on it.
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 8b22965c6f02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherFigment
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
