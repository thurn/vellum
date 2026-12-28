// Generated from the card store by `just card header`: notes go below the end marker.
//! Yukora, the Prisoner {2}{B}{B}
//! Legendary Creature — Demon Spirit, 5/5
//!
//! When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YukoraThePrisoner
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Ogre)),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
