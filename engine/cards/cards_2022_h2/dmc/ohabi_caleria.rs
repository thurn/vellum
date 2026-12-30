// Generated from the card store by `just card header`: notes go below the end marker.
//! Ohabi Caleria {1}{G}{W}
//! Legendary Creature — Elf Archer, 1/3
//!
//! Reach
//! Untap all Archers you control during each other player's untap step.
//! Whenever an Archer you control deals damage to a creature, you may pay {2}. If you do, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An Archer damaging a creature may draw, and untaps in their untap step")
                .battlefield(P0, &[Card::OhabiCaleria, Card::Forest, Card::Forest])
                .battlefield(P1, &[Prop::Vanilla])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.attacks_with(Card::OhabiCaleria),
                    THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.yes(),
                    ME.has_cards(Zone::Hand, 1),
                    ME.tapped(Card::OhabiCaleria, 1),
                    advance_to(2, TurnStep::Upkeep),
                    ME.tapped(Card::OhabiCaleria, 0),
                ]),
        ];
}
