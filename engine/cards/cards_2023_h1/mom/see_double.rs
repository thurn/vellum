// Generated from the card store by `just card header`: notes go below the end marker.
//! See Double {2}{U}{U}
//! Instant
//!
//! This spell can't be copied.
//! Choose one. If an opponent has eight or more cards in their graveyard, you may choose both
//! instead.
//! • Copy target spell. You may choose new targets for the copy. (A copy of a permanent spell
//! becomes a token.)
//! • Create a token that's a copy of target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EIGHT_IN_AN_OPPONENTS_GRAVEYARD: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&graveyard_of(&Players::You)),
    ),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::SeeDouble
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(&copy_spell(target()), &[TargetSpec::spell()]),
            Mode::new(&create_copy(you(), target()), &[TargetSpec::creature()]),
        ])
        .with_extra(&ExtraModes {
            condition: EIGHT_IN_AN_OPPONENTS_GRAVEYARD,
            max: 2,
            optional: true,
        }),
    )
    .cant_be_copied()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::SeeDouble;
    const CREATURE: &str = Prop::GreenWhiteCreature;
    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .hand(P0, &[SPELL, SPELL])
            .battlefield(P0, &[Card::Island; 8])
            .graveyard(P1, &[Card::Plains; 8])
            .battlefield(P1, &[CREATURE])
            .titled("See Double takes both modes and can't copy another See Double")
            .actions(&[
                ME.casts(SPELL),
                ME.casts(SPELL),
                mode(0),
                mode(1),
                Resolve,
                ME.controls(CREATURE, 1),
                Resolve,
                ME.controls(CREATURE, 2),
                THEM.controls(CREATURE, 1),
            ]),
        Scenario::new("testcopyonstack")
            .titled("a copy of a Room spell enters with the same door unlocked")
            .interaction(&["Bottomless Pool // Locker Room"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Memnite",
                    "Ornithopter",
                ],
            )
            .hand(P0, &["Bottomless Pool // Locker Room", "See Double"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Bottomless Pool // Locker Room"),
                Action::cast(P0, "See Double"),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::choose(P0, DecisionKind::Target, "Memnite"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Memnite"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Ornithopter"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Bottomless Pool // Locker Room",
                    count: 2,
                }),
            ]),
    ];
}
