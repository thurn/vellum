// Generated from the card store by `just card header`: notes go below the end marker.
//! Ohabi Caleria {1}{G}{W}
//! Legendary Creature — Elf Archer, 1/3
//!
//! Reach
//! Untap all Archers you control during each other player's untap step.
//! Whenever an Archer you control deals damage to a creature, you may pay {2}. If you do, draw a
//! card.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(Filter::All(&[
            Filter::Subtype(Subtype::Archer),
            Filter::Whose(&Players::You),
        ])),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::OhabiCaleria
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&UNTAPS),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Archer),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
