// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischievous Pup {2}{W}
//! Creature — Dog, 3/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, return up to one other target permanent you control to its owner's
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MischievousPup
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
        .effect(&return_to_hand(target()))])
    .card();
