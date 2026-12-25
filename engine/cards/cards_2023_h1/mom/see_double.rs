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
    const POWER: &str = Card::DisplayOfPower;
    const LANDS: [&str; 4] = [Card::Island; 4];

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .hand(P0, &[SPELL])
            .battlefield(P0, &LANDS)
            .graveyard(P1, &[Card::Plains; 8])
            .battlefield(P1, &[CREATURE])
            .titled("See Double takes both modes and copies a creature")
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                mode(1),
                Resolve,
                ME.controls(CREATURE, 1),
                THEM.controls(CREATURE, 1),
            ]),
        Scenario::setup()
            .hand(P0, &[SPELL, POWER])
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[CREATURE])
            .titled("See Double can't be copied")
            .actions(&[
                ME.casts(SPELL),
                mode(1),
                ME.casts(POWER),
                ME.targets(SPELL),
                Resolve,
                Resolve,
                ME.controls(CREATURE, 1),
            ]),
    ];
}
