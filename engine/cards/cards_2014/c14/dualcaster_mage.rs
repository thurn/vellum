// Generated from the card store by `just card header`: notes go below the end marker.
//! Dualcaster Mage {1}{R}{R}
//! Creature — Human Wizard, 2/2
//!
//! Flash
//! When this creature enters, copy target instant or sorcery spell. You may choose new targets for
//! the copy.
// End of the generated card header.
// Provisional (unread 43b1004fd346, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DualcasterMage
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&copy_spell(target()))])
    .card();
