// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychogenic Probe {2}
//! Artifact
//!
//! Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2
//! damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychogenicProbe
    .abilities(
        &[Ability::triggered(&Trigger::shuffles(Players::EachPlayer))
            .effect(&deal_damage_to(that_player(), 2))],
    )
    .card();
