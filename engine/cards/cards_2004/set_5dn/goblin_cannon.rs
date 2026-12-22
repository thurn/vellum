// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Cannon {4}
//! Artifact
//!
//! {2}: This artifact deals 1 damage to any target. Sacrifice this artifact.
// End of the generated card header.
// Phase draft 0087c94913c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinCannon
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            sacrifice(this()),
        ]))])
    .card();
