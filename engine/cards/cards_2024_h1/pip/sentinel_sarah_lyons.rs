// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel Sarah Lyons {3}{R}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! Haste
//! As long as an artifact entered the battlefield under your control this turn, creatures you
//! control get +2/+2.
//! Battalion — Whenever Sentinel Sarah Lyons and at least two other creatures attack, Sentinel
//! Sarah Lyons deals damage equal to the number of artifacts you control to target player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelSarahLyons
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::BATTALION)
            .battalion()
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sentinel Sarah Lyons grows only on a turn an artifact entered")
            .interaction(&[Card::DarksteelRelic])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::SentinelSarahLyons])
            .hand(P0, &[Card::DarksteelRelic])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SentinelSarahLyons,
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
                Action::pass(P0),
                Action::cast(P0, Card::DarksteelRelic),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SentinelSarahLyons,
                    token: false,
                    power: 6,
                    toughness: 6,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SentinelSarahLyons,
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
        Scenario::new("an opponent's artifact does not grow Sentinel Sarah Lyons")
            .interaction(&[Card::VedalkenOrrery, Card::DarksteelRelic])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::SentinelSarahLyons])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::VedalkenOrrery])
            .hand(P1, &[Card::DarksteelRelic])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P1, Card::DarksteelRelic),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SentinelSarahLyons,
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
        Scenario::new("an artifact that entered before Sentinel Sarah Lyons still counts")
            .interaction(&[Card::Plateau, Card::DarksteelRelic])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                ],
            )
            .hand(P0, &[Card::SentinelSarahLyons, Card::DarksteelRelic])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DarksteelRelic),
                Action::cast(P0, Card::SentinelSarahLyons),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SentinelSarahLyons,
                    token: false,
                    power: 6,
                    toughness: 6,
                }),
            ]),
    ];
}
