// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Giant {5}{W}
//! Creature — Giant, 5/7
//!
//! Vigilance
//! Whenever this creature becomes blocked by a creature, exile that creature until this creature
//! leaves the battlefield.
// End of the generated card header.
// Provisional (unread aa3f8deb2917, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingGiant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&exile_until_this_leaves(that_card()))])
    .card();
