// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenth District Veteran {2}{W}
//! Creature — Human Soldier, 2/3
//!
//! Vigilance
//! Whenever this creature attacks, untap another target creature you control.
// End of the generated card header.
// Phase draft 16c0028e9a7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenthDistrictVeteran
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&Effect::Untap(target()))])
    .card();
