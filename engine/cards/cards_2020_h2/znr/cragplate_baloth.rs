// Generated from the card store by `just card header`: notes go below the end marker.
//! Cragplate Baloth {5}{G}{G}
//! Creature — Beast, 6/6
//!
//! Kicker {2}{G}
//! This spell can't be countered.
//! Hexproof, haste
//! If this creature was kicked, it enters with four +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 7d26c232fc53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CragplateBaloth
    .keywords(Keywords::HASTE.union(Keywords::HEXPROOF))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
