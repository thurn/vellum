// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Gatecrasher {3}{R}
//! Creature — Ogre Rogue, 3/3
//!
//! When this creature enters, destroy target creature with defender.
// End of the generated card header.
// Provisional (unread 8fcaf20a4f5b, rulings, ui): `just set debt` says what is left to settle.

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
