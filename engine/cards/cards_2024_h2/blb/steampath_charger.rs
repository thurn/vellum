// Generated from the card store by `just card header`: notes go below the end marker.
//! Steampath Charger {1}{R}
//! Creature — Lizard Warlock, 2/1
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! When this creature dies, it deals 1 damage to target player.
// End of the generated card header.
// Phase draft daec30fb9e4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteampathCharger
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::player())
            .effect(&deal_damage_to(target_player(), 1)),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
