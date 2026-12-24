// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of Faith {1}{W}{W}
//! Creature — Spirit Knight, 3/2
//!
//! Flash
//! Vigilance
//! When this creature enters, any number of other target creatures you control phase out. (Treat
//! them and anything attached to them as though they don't exist until their controller's next
//! turn.)
// End of the generated card header.
// Phase draft f18bb6533f90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfFaith
    .keywords(Keywords::FLASH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&phase_out(target()))])
    .card();
