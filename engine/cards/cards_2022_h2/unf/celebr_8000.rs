// Generated from the card store by `just card header`: notes go below the end marker.
//! Celebr-8000 {5}
//! Artifact Creature — Clown Robot, 3/3
//!
//! At the beginning of combat on your turn, roll two six-sided dice. For each result of 1, this
//! creature gets +1/+1 until end of turn. For each other result, it gains the indicated ability
//! until end of turn. If you rolled doubles, it also gains double strike until end of turn.
//! • 2 — menace
//! • 3 — vigilance
//! • 4 — lifelink
//! • 5 — flying
//! • 6 — indestructible
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn gains(keyword: &'static [Modification]) -> Effect {
    modify(this(), keyword, Duration::EndOfTurn)
}

pub static CARD: CardDef = Printed::Celebr8000
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &Effect::roll_dice(
                &Amount::Fixed(2),
                6,
                &[
                    each_result(
                        1,
                        1,
                        &[gains(&[Modification::ModifyPtBy {
                            power: &Amount::ThatMany,
                            toughness: &Amount::ThatMany,
                            signs: PtSigns::Plus,
                        }])],
                    ),
                    each_result(
                        2,
                        2,
                        &[gains(&[Modification::AddKeywords(Keywords::MENACE)])],
                    ),
                    each_result(
                        3,
                        3,
                        &[gains(&[Modification::AddKeywords(Keywords::VIGILANCE)])],
                    ),
                    each_result(
                        4,
                        4,
                        &[gains(&[Modification::AddKeywords(Keywords::LIFELINK)])],
                    ),
                    each_result(
                        5,
                        5,
                        &[gains(&[Modification::AddKeywords(Keywords::FLYING)])],
                    ),
                    each_result(
                        6,
                        6,
                        &[gains(&[Modification::AddKeywords(
                            Keywords::INDESTRUCTIBLE,
                        )])],
                    ),
                    each_result(
                        0,
                        u8::MAX,
                        &[if_then(
                            Condition::RolledDoubles,
                            &gains(&[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)]),
                        )],
                    ),
                ],
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Celebr-8000 counts each 1 and gains double strike for doubles")
            .rolls(&[1, 1])
            .battlefield(P0, &[Card::Celebr8000])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.pt(Card::Celebr8000, 5, 5),
                ME.passes(),
                ME.attacks_with(Card::Celebr8000),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(10),
            ]),
        Scenario::new("Celebr-8000 gains a keyword once for two equal results, and double strike")
            .rolls(&[4, 4])
            .battlefield(P0, &[Card::Celebr8000])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.pt(Card::Celebr8000, 3, 3),
                ME.passes(),
                ME.attacks_with(Card::Celebr8000),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
                ME.life(26),
            ]),
        Scenario::new("Celebr-8000 gains lifelink and grows for a mixed roll")
            .rolls(&[1, 4])
            .battlefield(P0, &[Card::Celebr8000])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.pt(Card::Celebr8000, 4, 4),
                ME.passes(),
                ME.attacks_with(Card::Celebr8000),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.life(24),
            ]),
        Scenario::new("Celebr-8000 reads no doubles from a result Barbarian Class ignores")
            .interaction(&[Card::BarbarianClass])
            .rolls(&[4, 1, 1])
            .battlefield(P0, &[Card::Celebr8000, Card::BarbarianClass])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.pt(Card::Celebr8000, 4, 4),
                ME.passes(),
                ME.attacks_with(Card::Celebr8000),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.life(24),
            ]),
    ];
}
