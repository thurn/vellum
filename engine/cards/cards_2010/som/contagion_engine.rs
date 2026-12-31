// Generated from the card store by `just card header`: notes go below the end marker.
//! Contagion Engine {6}
//! Artifact
//!
//! When this artifact enters, put a -1/-1 counter on each creature target player controls.
//! {4}, {T}: Proliferate twice. (Choose any number of permanents and/or players, then give each
//! another counter of each kind already there. Then do it again.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContagionEngine
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&add_counters(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                CounterKind::MinusOne,
                1,
            )),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .effect(&sequence(&[Effect::Proliferate, Effect::Proliferate])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Contagion Engine puts counters on creatures that have shroud or protection")
            .interaction(&[
                Card::BelovedChaplain,
                Card::PincherBeetles,
                Card::SacredWolf,
                Card::SilvercoatLion,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Mountain; 6])
            .hand(P0, &[Card::ContagionEngine])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::SilvercoatLion,
                    Card::PincherBeetles,
                    Card::SacredWolf,
                    Card::BelovedChaplain,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ContagionEngine),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::SilvercoatLion,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SacredWolf),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::BelovedChaplain),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::PincherBeetles),
                    count: 1,
                }),
            ]),
        Scenario::new("Contagion Engine proliferates twice over creatures and a planeswalker")
            .interaction(&[
                Card::AjaniGoldmane,
                Card::KalonianBehemoth,
                Card::PlatedSlagwurm,
                Card::TeysaEnvoyOfGhosts,
                Card::WallOfFrost,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::AjaniGoldmane,
                ],
            )
            .hand(P0, &[Card::ContagionEngine])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::WallOfFrost,
                    Card::KalonianBehemoth,
                    Card::PlatedSlagwurm,
                    Card::TeysaEnvoyOfGhosts,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, Card::ContagionEngine),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::ContagionEngine, 1),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::WallOfFrost),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::KalonianBehemoth),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::PlatedSlagwurm),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::TeysaEnvoyOfGhosts),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::AjaniGoldmane),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::WallOfFrost),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::KalonianBehemoth),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::PlatedSlagwurm),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::TeysaEnvoyOfGhosts),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::AjaniGoldmane),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AjaniGoldmane,
                    kind: CounterKind::Loyalty,
                    count: 6,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::KalonianBehemoth,
                    token: false,
                    power: 6,
                    toughness: 6,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::PlatedSlagwurm,
                    token: false,
                    power: 5,
                    toughness: 5,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::TeysaEnvoyOfGhosts,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::WallOfFrost,
                    token: false,
                    power: -3,
                    toughness: 4,
                }),
            ]),
    ];
}
