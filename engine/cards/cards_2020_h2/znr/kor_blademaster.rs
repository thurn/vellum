// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Blademaster {1}{W}
//! Creature — Kor Warrior, 1/1
//!
//! Double strike
//! Equipped Warriors you control have double strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorBlademaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Equipped,
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADEMASTER: &str = Card::KorBlademaster;
    const SPLITTER: &str = Card::Bonesplitter;
    const WARRIOR: &str = Card::CanyonMinotaur;
    const CLERIC: &str = Card::KeepersOfTheFaith;

    const fn equipping(name: &'static str, creature: &'static [&'static str]) -> Scenario {
        Scenario::new(name).battlefield(P0, creature)
    }

    pub const SCENARIOS: &[Scenario] = &[
        equipping(
            "An equipped Warrior has double strike",
            &[BLADEMASTER, WARRIOR, SPLITTER, Card::Plains],
        )
        .interaction(&[SPLITTER, WARRIOR])
        .actions(&[
            ME.activates(SPLITTER, 1),
            ME.targets(WARRIOR),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARRIOR),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10),
        ]),
        equipping(
            "An equipped creature that is no Warrior strikes once",
            &[BLADEMASTER, CLERIC, SPLITTER, Card::Plains],
        )
        .interaction(&[SPLITTER, CLERIC])
        .actions(&[
            ME.activates(SPLITTER, 1),
            ME.targets(CLERIC),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CLERIC),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
        equipping(
            "An unequipped Warrior strikes once",
            &[BLADEMASTER, WARRIOR],
        )
        .interaction(&[WARRIOR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARRIOR),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
        Scenario::new("An opponent's equipped Warrior strikes once")
            .interaction(&[SPLITTER, WARRIOR])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BLADEMASTER])
            .battlefield(P1, &[WARRIOR, SPLITTER, Card::Plains])
            .actions(&[
                THEM.activates(SPLITTER, 1),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(WARRIOR),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(15),
            ]),
    ];
}
