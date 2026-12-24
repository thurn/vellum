// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaching Hippocamp {3}{U}
//! Creature — Horse Fish, 3/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, untap another target creature you control.
// End of the generated card header.
// Provisional (unread 64bad1bc0833, rulings, ui): `just set debt` says what is left to settle.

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
