// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Savant {4}{R}
//! Creature — Ogre Wizard, 3/2
//!
//! When this creature enters, if {U} was spent to cast it, return target creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 2abc58d7bb87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreSavant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{U}")))
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
