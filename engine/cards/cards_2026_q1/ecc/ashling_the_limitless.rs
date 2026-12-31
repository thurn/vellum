// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling, the Limitless {2}{R}
//! Legendary Creature — Elemental Sorcerer, 2/3
//!
//! Elemental permanent spells you cast from your hand gain evoke {4} as you cast them. (If you cast
//! a spell for its evoke cost, it's sacrificed when it enters.)
//! Whenever you sacrifice a nontoken Elemental, create a token that's a copy of it. The token gains
//! haste until end of turn. At the beginning of your next end step, sacrifice it unless you pay
//! {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ELEMENTAL: Filter = Filter::Subtype(Subtype::Elemental);

const ELEMENTAL_PERMANENT_SPELLS: Filter =
    Filter::All(&[ELEMENTAL, Filter::Types(Types::PERMANENT)]);

const NONTOKEN_ELEMENTAL: Filter = Filter::All(&[nontoken(), ELEMENTAL]);

static YOU_SACRIFICE_AN_ELEMENTAL: Trigger =
    Trigger::sacrifices(Players::You, vellum_card::Subject::A(NONTOKEN_ELEMENTAL));

static EVOKE: [Ability; 1] = [Ability::evoke()];

pub static CARD: CardDef = Printed::AshlingTheLimitless
    .abilities(&[
        Ability::rule_change(&RuleChange::spells_gain_evoke(
            ELEMENTAL_PERMANENT_SPELLS,
            Zone::Hand,
            mana("{4}"),
        )),
        Ability::triggered(&YOU_SACRIFICE_AN_ELEMENTAL).effect(&sequence(&[
            create_copy(you(), Objects::TriggeredOn),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(2, those()),
        ])),
        // "At the beginning of your next end step, sacrifice it unless you pay {W}{U}{B}{R}{G}."
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next()).effect(
            &unless_pays(
                &sacrifice(carried_objects_you_control()),
                you(),
                mana("{W}{U}{B}{R}{G}"),
            ),
        ),
    ])
    .grants(&EVOKE)
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::The(ReferenceNoun::Token)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "A countered Elemental with Ashling's evoke isn't sacrificed when Reanimate returns it",
        )
        .interaction(&[Card::Reanimate, Card::ThornElemental])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::AshlingTheLimitless,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .hand(P0, &[Card::ThornElemental, Card::Reanimate])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::Island, Card::Island])
        .hand(P1, &[Card::Counterspell])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::Cast {
                player: P0,
                card: Card::ThornElemental,
                face: FaceIx::FRONT,
                costs: Castings::NONE.with_keyed(3),
            },
            Action::cast(P1, Card::Counterspell),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::cast(P0, Card::Reanimate),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::ThornElemental),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: Card::ThornElemental,
                count: 1,
            }),
        ]),
        Scenario::new("Ashling's payment trigger still sacrifices the copy after Ashling dies")
            .interaction(&[Card::Murder, Card::ThornElemental])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::AshlingTheLimitless,
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::ThornElemental, Card::Murder])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::Swamp, 0),
                Action::activate(P0, Card::Swamp, 0),
                Action::activate(P0, Card::Swamp, 0),
                Action::activate(P0, Card::Swamp, 0),
                Action::Cast {
                    player: P0,
                    card: Card::ThornElemental,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_keyed(3),
                },
                Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::Swamp, 0),
                Action::activate(P0, Card::Swamp, 0),
                Action::activate(P0, Card::Swamp, 0),
                Action::cast(P0, Card::Murder),
                Action::choose(P0, DecisionKind::Target, Card::AshlingTheLimitless),
                Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::AshlingTheLimitless),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::ThornElemental),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ThornElemental,
                    count: 1,
                }),
            ]),
    ];
}
