// Generated from the card store by `just card header`: notes go below the end marker.
//! Spikeshell Harrier {4}{U}
//! Artifact Creature — Robot Turtle, 4/4
//!
//! When this creature enters, return target creature or Vehicle an opponent controls to its owner's
//! hand. If that opponent's speed is greater than each other player's speed, reduce that opponent's
//! speed by 1. This effect can't reduce their speed below 1.
// End of the generated card header.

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
