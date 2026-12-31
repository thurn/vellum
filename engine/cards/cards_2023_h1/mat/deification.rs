// Generated from the card store by `just card header`: notes go below the end marker.
//! Deification {1}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a planeswalker type.
//! Planeswalkers you control of the chosen type have hexproof.
//! As long as you control a creature, if damage dealt to a planeswalker you control of the chosen
//! type would result in all loyalty counters on it being removed, instead all but one of those
//! counters are removed.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS_OF_THE_CHOSEN_TYPE: Filter = Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Whose(&Players::You),
    Filter::Chosen(ChosenKind::PlaneswalkerType),
]);

pub static CARD: CardDef = Printed::Deification
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::PlaneswalkerType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOURS_OF_THE_CHOSEN_TYPE),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::replacing(&Replacement::leave_one_loyalty(&YOURS_OF_THE_CHOSEN_TYPE))
            .only_if(&exists(&permanents(creature_you_control()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEIFICATION: &str = Card::Deification;

    /// `Prop::Planeswalker` is a Jace with loyalty 3, and `Prop::GreenCreature` a 2/2.
    pub const SCENARIOS: &[Scenario] = &[
        // Two 2/2 creatures deal the Jace 4 damage at once, which leaves one of its three loyalty
        // counters.
        Scenario::new("Deification leaves a Jace one loyalty counter")
            .hand(P0, &[DEIFICATION])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Prop::Planeswalker,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
            .actions(&[
                ME.casts(DEIFICATION),
                Resolve,
                ME.chooses_named("Jace"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has_loyalty(Prop::Planeswalker, 1),
                ME.life(20),
            ]),
        // A ruling: it "will apply to a planeswalker dealt combat damage in the same combat damage
        // step that its controller's last creature is destroyed".
        Scenario::new("Deification applies as your last creature dies in the same combat")
            .hand(P0, &[DEIFICATION])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Prop::Planeswalker,
                    Prop::GreenCreature,
                ],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::GreenCreature),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 3),
                ],
            )
            .actions(&[
                ME.casts(DEIFICATION),
                Resolve,
                ME.chooses_named("Jace"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                advance_to(2, TurnStep::PostcombatMain),
                ME.controls(Prop::GreenCreature, 0),
                ME.has_loyalty(Prop::Planeswalker, 1),
            ]),
        Scenario::new("Deification leaves no counter while you control no creature")
            .hand(P0, &[DEIFICATION])
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Planeswalker])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
            .actions(&[
                ME.casts(DEIFICATION),
                Resolve,
                ME.chooses_named("Jace"),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Prop::Planeswalker, 1),
            ]),
        Scenario::new("Deification does nothing for a planeswalker of another type")
            .hand(P0, &[DEIFICATION])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Prop::Planeswalker,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
            .actions(&[
                ME.casts(DEIFICATION),
                Resolve,
                ME.chooses_named("Another planeswalker type"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Prop::Planeswalker, 1),
            ]),
        Scenario::new(
            "Deification keeps one loyalty on the chosen planeswalker under Lightning Bolt",
        )
        .interaction(&[
            Card::ChandraDressedToKill,
            Card::TibaltTheFiendBlooded,
            Card::Memnite,
            Card::LightningBolt,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::ChandraDressedToKill,
                Card::TibaltTheFiendBlooded,
                Card::Memnite,
            ],
        )
        .hand(
            P0,
            &[
                Card::Deification,
                Card::LightningBolt,
                Card::LightningBolt,
                Card::LightningBolt,
                Card::LightningBolt,
            ],
        )
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, Card::Deification),
            Action::pass(P0),
            Action::answer(
                P0,
                DecisionKind::ChooseObject,
                Pick::Named { name: "Chandra" },
            ),
            Action::cast(P0, Card::LightningBolt),
            Action::choose(P0, DecisionKind::Target, Card::TibaltTheFiendBlooded),
            Action::pass(P0),
            Action::cast(P0, Card::LightningBolt),
            Action::choose(P0, DecisionKind::Target, Card::ChandraDressedToKill),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::TibaltTheFiendBlooded),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::ChandraDressedToKill),
                count: 0,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::ChandraDressedToKill,
                kind: CounterKind::Loyalty,
                count: 1,
            }),
        ]),
        Scenario::new("Deification keeps one loyalty on Tibalt under Burn Down the House")
            .interaction(&[
                Card::ChandraDressedToKill,
                Card::TibaltTheFiendBlooded,
                Card::Memnite,
                Card::BurnDownTheHouse,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::ChandraDressedToKill,
                    Card::TibaltTheFiendBlooded,
                    Card::Memnite,
                ],
            )
            .hand(P0, &[Card::Deification])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P1, &[Card::BurnDownTheHouse])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Deification),
                Action::answer(
                    P0,
                    DecisionKind::ChooseObject,
                    Pick::Named { name: "Chandra" },
                ),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::cast(P1, Card::BurnDownTheHouse),
                Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Memnite),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::TibaltTheFiendBlooded),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::ChandraDressedToKill),
                    count: 0,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::ChandraDressedToKill,
                    kind: CounterKind::Loyalty,
                    count: 1,
                }),
            ]),
    ];
}
