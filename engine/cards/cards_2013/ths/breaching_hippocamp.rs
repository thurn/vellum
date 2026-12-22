// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaching Hippocamp {3}{U}
//! Creature — Horse Fish, 3/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, untap another target creature you control.
// End of the generated card header.
// Phase draft 64bad1bc0833: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreachingHippocamp
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&Effect::Untap(target()))])
    .card();
