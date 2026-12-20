// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Longneck {2}{G}
//! Enchantment Creature — Horror, 4/2
//!
//! Reach
//! When this creature dies, you gain 2 life.
// End of the generated card header.
// Phase draft 4183d3493e92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingLongneck
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 2))])
    .card();
