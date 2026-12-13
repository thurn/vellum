// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper Tablet {2}
//! Artifact
//!
//! At the beginning of each player's upkeep, this artifact deals 1 damage to that player.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperTablet
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
