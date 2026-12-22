// Generated from the card store by `just card header`: notes go below the end marker.
//! Wu Scout {1}{U}
//! Creature — Human Soldier Scout, 1/1
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! When this creature enters, look at target opponent's hand.
// End of the generated card header.
// Phase draft 48d6b9aae9fb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WuScout
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
