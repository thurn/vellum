// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Intolerance {2}
//! Artifact
//!
//! At the beginning of each player's upkeep, if there are four or more basic land types among lands
//! that player controls, this artifact deals 3 damage to that player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskOfIntolerance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents_controlled_by(&that_player(), Filter::Types(Types::LAND)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&deal_damage_to(that_player(), 3)),
    ])
    .card();
