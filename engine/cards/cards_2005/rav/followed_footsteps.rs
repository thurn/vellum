// Generated from the card store by `just card header`: notes go below the end marker.
//! Followed Footsteps {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, create a token that's a copy of enchanted creature.
// End of the generated card header.
// Phase draft ad8dcb61eca5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FollowedFootsteps
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&create_copy(you(), Objects::AttachedTo)),
    ])
    .card();
