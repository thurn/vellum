// Generated from the card store by `just card header`: notes go below the end marker.
//! Deputy of Acquittals {W}{U}
//! Creature — Human Wizard, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, you may return another target creature you control to its owner's
//! hand.
// End of the generated card header.
// Phase draft 2a681d9d2b28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeputyOfAcquittals
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
