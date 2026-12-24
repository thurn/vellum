// Generated from the card store by `just card header`: notes go below the end marker.
//! Spikeshell Harrier {4}{U}
//! Artifact Creature — Robot Turtle, 4/4
//!
//! When this creature enters, return target creature or Vehicle an opponent controls to its owner's
//! hand. If that opponent's speed is greater than each other player's speed, reduce that opponent's
//! speed by 1. This effect can't reduce their speed below 1.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_OPPONENT: Players = Players::ControllerOf(target());

pub static CARD: CardDef = Printed::SpikeshellHarrier
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Speed(THAT_OPPONENT),
                    Comparison::MoreThan,
                    Amount::Most(
                        Players::EachOther(&THAT_OPPONENT),
                        &Amount::Speed(Players::You),
                    ),
                ),
                &Effect::ChangeSpeed {
                    player: THAT_OPPONENT,
                    by: -1,
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARRIER: &str = Card::SpikeshellHarrier;
    const THEIRS: &str = Prop::Flier;
    const ISLANDS: [&str; 5] = [Card::Island; 5];

    pub const SCENARIOS: &[Scenario] = &[
        // "Players do not have speed until a rule or effect sets their speed to a specific
        // value." (CR 702.179b)
        Scenario::new("With no player having a speed, nothing is reduced")
            .battlefield(P0, &ISLANDS)
            .battlefield(P1, &[THEIRS])
            .hand(P0, &[HARRIER])
            .actions(&[
                ME.casts(HARRIER),
                Resolve,
                Resolve,
                ME.speed(0),
                THEM.speed(0),
            ]),
        Scenario::new("An opponent at speed 3 against your 2 goes down to 2")
            .battlefield(P0, &ISLANDS)
            .battlefield(P1, &[THEIRS])
            .hand(P0, &[HARRIER])
            .speed(P0, 2)
            .speed(P1, 3)
            .actions(&[
                ME.casts(HARRIER),
                Resolve,
                Resolve,
                ME.speed(2),
                THEM.speed(2),
            ]),
    ];
}
