// Generated from the card store by `just card header`: notes go below the end marker.
//! Kang Dynasty {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — For each opponent, tap up to one target creature that player controls. Goad those
//! creatures. Until your next turn, whenever any of those creatures deals combat damage to a
//! player, draw a card.
//! III — Target creature you control gets +1/+1 until end of turn for each card in your hand and
//! can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::KangDynasty
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&sequence(&[
                Effect::Tap(target()),
                goad(target()),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::Carried(Filter::Any),
                Dealing::Combat,
                DealtTo::Player,
            )
            .until(Duration::UntilYourNextTurn),
        )
        .effect(&draw(you(), 1)),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                        &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                    )],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Kang Dynasty draws once for each combat damage step of a double striker",
            )
            .interaction(&["Fencing Ace"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Island", "Island", "Island", "Island"])
            .hand(P0, &["Kang Dynasty"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Fencing Ace"])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::cast(P0, "Kang Dynasty"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 2,
                }),
            ]),
        ];
}
