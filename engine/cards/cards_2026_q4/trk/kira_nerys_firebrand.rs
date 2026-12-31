// Generated from the card store by `just card header`: notes go below the end marker.
//! Kira Nerys, Firebrand {1}{R}{W}
//! Legendary Creature — Bajoran Soldier, 4/3
//!
//! Trample
//! If a creature you control would enter while you control an attacking creature, instead it enters
//! tapped and attacking.
//! Whenever another creature you control enters, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::KiraNerysFirebrand
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enter_tapped_and_attacking(&YOUR_CREATURE)).only_if(
            &exists(&permanents(Filter::All(&[
                Filter::Attacking,
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::Another(YOUR_CREATURE),
        ))
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIRA: &str = Card::KiraNerysFirebrand;
    const DEFENDER: &str = Card::DefenderOfLaw;
    const ALARM: &str = Card::RaiseTheAlarm;
    const SOLDIER: &str = "Soldier Token";

    const PLAINS: &[&str] = &[Card::Plains, Card::Plains, Card::Plains];

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .at(1, P0, TurnStep::PrecombatMain);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature cast while Kira Nerys attacks enters tapped and attacking")
            .interaction(&[DEFENDER])
            .hand(P0, &[DEFENDER])
            .battlefield(P0, PLAINS)
            .permanents(P0, &[Permanent::new(KIRA)])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KIRA),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.casts(DEFENDER),
                Resolve,
                ME.attacking(DEFENDER, 1),
                ME.tapped(DEFENDER, 1),
                Resolve,
                ME.pt(DEFENDER, 3, 2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
            ]),
        Scenario::new("With no attacking creature Kira Nerys lets a creature enter untapped")
            .interaction(&[DEFENDER])
            .hand(P0, &[DEFENDER])
            .battlefield(P0, PLAINS)
            .permanents(P0, &[Permanent::new(KIRA)])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(DEFENDER),
                Resolve,
                ME.attacking(DEFENDER, 0),
                ME.tapped(DEFENDER, 0),
            ]),
        Scenario::new("Each of two tokens Kira Nerys has attack may attack something else")
            .interaction(&[ALARM])
            .hand(P0, &[ALARM])
            .battlefield(P0, PLAINS)
            .permanents(P0, &[Permanent::new(KIRA)])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KIRA),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.casts(ALARM),
                Resolve,
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.attacking(SOLDIER, 2),
                ME.tapped(SOLDIER, 2),
                ME.chooses(DecisionKind::TriggerOrder, KIRA),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
                THEM.has_loyalty(Prop::Planeswalker, 1),
            ]),
        POD.titled("Kira Nerys's controller chooses which opponent the new creature attacks")
            .interaction(&[DEFENDER])
            .hand(P0, &[DEFENDER])
            .battlefield(P0, PLAINS)
            .permanents(P0, &[Permanent::new(KIRA)])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KIRA),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.casts(DEFENDER),
                Resolve,
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(16),
                Player(P2).life(17),
            ]),
        Scenario::new("Kira Nerys has a Cackling Counterpart token enter attacking")
            .interaction(&[Card::CacklingCounterpart])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::KiraNerysFirebrand,
                    "Grizzly Bears",
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::CacklingCounterpart])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, "Grizzly Bears"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P0, Card::CacklingCounterpart),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Grizzly Bears",
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Grizzly Bears",
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Grizzly Bears",
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
            ]),
        Scenario::new("An Ambush Viper and its Double Major copy both enter attacking")
            .interaction(&[Card::AmbushViper, Card::DoubleMajor])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::KiraNerysFirebrand,
                    "Grizzly Bears",
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .hand(P0, &["Ambush Viper", Card::DoubleMajor])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, "Grizzly Bears"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::activate(P0, Card::Forest, 0),
                Action::activate(P0, Card::Forest, 0),
                Action::cast(P0, "Ambush Viper"),
                Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::activate(P0, Card::Forest, 0),
                Action::activate(P0, Card::Island, 0),
                Action::cast(P0, Card::DoubleMajor),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Ambush Viper",
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Ambush Viper",
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Ambush Viper",
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 12,
                }),
            ]),
    ];
}
