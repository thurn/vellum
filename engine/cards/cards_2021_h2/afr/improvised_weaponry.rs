// Generated from the card store by `just card header`: notes go below the end marker.
//! Improvised Weaponry {2}{R}
//! Sorcery
//!
//! Improvised Weaponry deals 2 damage to any target. Create a Treasure token. (It's an artifact
//! with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 84f51c82015f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ImprovisedWeaponry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
