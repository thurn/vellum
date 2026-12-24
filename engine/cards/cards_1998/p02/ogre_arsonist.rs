// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Arsonist {4}{R}
//! Creature — Ogre, 3/3
//!
//! When this creature enters, destroy target land.
// End of the generated card header.
// Provisional (unread 6c70edf25c79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreArsonist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
