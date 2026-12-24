// Generated from the card store by `just card header`: notes go below the end marker.
//! Nobody {1}{U/R}{U/R}
//! Artifact Creature — Human Hero, 3/2
//!
//! When this creature enters, return up to one other target artifact you control to its owner's
//! hand. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 3757ddfa81f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nobody
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[return_to_hand(target()), scry(you(), 1)]))])
    .card();
