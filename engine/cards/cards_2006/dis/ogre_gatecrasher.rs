// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Gatecrasher {3}{R}
//! Creature — Ogre Rogue, 3/3
//!
//! When this creature enters, destroy target creature with defender.
// End of the generated card header.
// Phase draft 8fcaf20a4f5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreGatecrasher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
