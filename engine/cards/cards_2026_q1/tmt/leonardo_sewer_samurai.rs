// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo, Sewer Samurai {3}{W}
//! Legendary Creature — Mutant Ninja Turtle Samurai, 3/3
//!
//! Sneak {2}{W}{W}
//! Double strike
//! During your turn, you may cast creature spells with power or toughness 1 or less from your
//! graveyard. If you cast a spell this way, that creature enters with a finality counter on it. (If
//! a creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FROM_GRAVEYARD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastFromGraveyard {
        spells: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[power_at_most(1), toughness_at_most(1)]),
        ]),
        parts: &[],
        enters_with: Some(CounterKind::Finality),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::LeonardoSewerSamurai
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::rule_change(&FROM_GRAVEYARD).only_if(&Condition::TurnOf(Players::You))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{2}{W}{W}"))])
    .card();
