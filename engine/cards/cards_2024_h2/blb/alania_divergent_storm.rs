// Generated from the card store by `just card header`: notes go below the end marker.
//! Alania, Divergent Storm {3}{U}{R}
//! Legendary Creature — Otter Wizard, 3/5
//!
//! Whenever you cast a spell, if it's the first instant spell, the first sorcery spell, or the
//! first Otter spell other than Alania you've cast this turn, you may have target opponent draw a
//! card. If you do, copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KINDS: [Filter; 3] = [
    Filter::Types(Types::INSTANT),
    Filter::Types(Types::SORCERY),
    Filter::Subtype(Subtype::Otter),
];

static FIRST: Condition = Condition::FirstCastThisTurn {
    filters: &KINDS,
    besides_this: true,
};

pub static CARD: CardDef = Printed::AlaniaDivergentStorm
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, Filter::Any) })
            .triggers_while(&FIRST)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may(you(), &draw(target_player(), 1)),
                if_then(if_you_do(), &copy_spell(that_card())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Alania copies the first Otter spell of a later turn again")
                .interaction(&[Card::CoruscationMage, Card::StormcatchMentor])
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
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(
                    P0,
                    &[
                        Card::CoruscationMage,
                        Card::StormcatchMentor,
                        Card::AlaniaDivergentStorm,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::AlaniaDivergentStorm),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::StormcatchMentor),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::cast(P0, Card::CoruscationMage),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::StormcatchMentor,
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::AlaniaDivergentStorm,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::CoruscationMage,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
