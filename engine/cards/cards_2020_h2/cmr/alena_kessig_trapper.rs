// Generated from the card store by `just card header`: notes go below the end marker.
//! Alena, Kessig Trapper {4}{R}
//! Legendary Creature — Human Scout, 4/3
//!
//! First strike
//! {T}: Add an amount of {R} equal to the greatest power among creatures you control that entered
//! this turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlenaKessigTrapper
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Red,
                Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::EnteredThisTurn,
                    ])),
                ),
            )],
        ),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Alena adds red mana equal to the greatest power among creatures that entered this turn",
    )
    .interaction(&[Card::FrostWalker])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::AlenaKessigTrapper, Card::Island, Card::Island])
    .hand(
        P0,
        &[
            Card::FrostWalker,
            Card::BarbarianHorde,
            Card::BarbarianHorde,
        ],
    )
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: Card::BarbarianHorde,
            available: false,
        }),
        Action::cast(P0, Card::FrostWalker),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: Card::BarbarianHorde,
            available: true,
        }),
        Action::cast(P0, Card::BarbarianHorde),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 5,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: Card::BarbarianHorde,
            available: false,
        }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 5,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::BarbarianHorde,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: Some(Card::BarbarianHorde),
            count: 1,
        }),
    ])];
}
