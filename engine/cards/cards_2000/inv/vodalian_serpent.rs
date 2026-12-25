// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Serpent {3}{U}
//! Creature — Serpent, 2/2
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! This creature can't attack unless defending player controls an Island.
//! If this creature was kicked, it enters with four +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 389f2080ff47, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianSerpent
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
