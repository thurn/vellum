// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for Pure Flame {R}
//! Enchantment
//!
//! Whenever a source you control deals damage to an opponent, you may put a quest counter on this
//! enchantment.
//! Remove four quest counters from this enchantment and sacrifice it: If any source you control
//! would deal damage to a permanent or player this turn, it deals double that damage to that
//! permanent or player instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Dealing, DealtTo, Rewrite, Subject};

static FROM_YOU: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::QuestForPureFlame
    .abilities(&[
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Any,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::of_parts(&[
            CostPart::remove_n(CounterKind::Quest, 4),
            CostPart::SACRIFICE,
        ]))
        .effect(&Effect::ReplaceDamage {
            matching: &FROM_YOU,
            rewrite: Rewrite::Multiply(2),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();
