// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Clock {4}
//! Artifact
//!
//! At the beginning of each player's upkeep, that player returns a permanent they control to its
//! owner's hand unless they pay 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodClock
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(&unless(
            &sequence(&[
                choose(
                    that_player(),
                    permanents_controlled_by(&that_player(), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
            that_player(),
            Cost::of_parts(&[CostPart::Life(2)]),
        )),
    ])
    .card();
