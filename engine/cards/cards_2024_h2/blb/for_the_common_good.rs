// Generated from the card store by `just card header`: notes go below the end marker.
//! For the Common Good {X}{X}{G}
//! Sorcery
//!
//! Create X tokens that are copies of target token you control. Then tokens you control gain
//! indestructible until your next turn. You gain 1 life for each token you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForTheCommonGood
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Token,
            yours(),
        ])))
        .effect(&sequence(&[
            Effect::CreateCopies {
                player: you(),
                of: target(),
                count: Amount::X,
                except: None,
                arrival: &Arrival::NONE,
            },
            modify(
                permanents(Filter::All(&[Filter::Token, yours()])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::UntilYourNextTurn,
            ),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[Filter::Token, yours()]))),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::RABBIT_TOKEN;

    const COMMON_GOOD: &str = Card::ForTheCommonGood;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "For the Common Good copies a token and protects it until your next turn",
            )
            .interaction(&[Card::HopToIt, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[Card::HopToIt, COMMON_GOOD])
            .hand(P1, &[Card::LightningBolt; 2])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::HopToIt),
                Resolve,
                ME.casts(COMMON_GOOD),
                ME.x(2),
                Resolve,
                ME.controls(RABBIT_TOKEN, 5),
                ME.life(25),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::LightningBolt),
                THEM.targets(RABBIT_TOKEN),
                Resolve,
                ME.controls(RABBIT_TOKEN, 5),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(RABBIT_TOKEN),
                ME.controls(RABBIT_TOKEN, 4),
            ]),
        ];
}
