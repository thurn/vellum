// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Arsonist {4}{R}
//! Creature — Ogre, 3/3
//!
//! When this creature enters, destroy target land.
// End of the generated card header.
// Phase draft 6c70edf25c79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreArsonist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
