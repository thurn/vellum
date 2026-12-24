// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Recluse {3}{R}
//! Creature — Ogre Warrior, 5/4
//!
//! Whenever a player casts a spell, tap this creature.
// End of the generated card header.
// Provisional (unread 9d5f4be4be15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreRecluse
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&Effect::Tap(this())),
    ])
    .card();
