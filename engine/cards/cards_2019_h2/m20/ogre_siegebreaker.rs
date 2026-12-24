// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Siegebreaker {2}{B}{R}
//! Creature — Ogre Berserker, 4/3
//!
//! {2}{B}{R}: Destroy target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread 7e596f43efa2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreSiegebreaker
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&destroy(target()))])
    .card();
