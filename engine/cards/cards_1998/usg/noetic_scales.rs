// Generated from the card store by `just card header`: notes go below the end marker.
//! Noetic Scales {4}
//! Artifact
//!
//! At the beginning of each player's upkeep, return to its owner's hand each creature that player
//! controls with power greater than the number of cards in their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoeticScales
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &return_to_hand(permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(
                        Stat::Power,
                        Comparison::MoreThan,
                        StatValue::Amount(&Amount::Count(&hand_of(&Players::ThatPlayer))),
                    ),
                ]),
            )),
        ),
    ])
    .card();
