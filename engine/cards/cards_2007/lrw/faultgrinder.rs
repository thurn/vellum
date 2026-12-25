// Generated from the card store by `just card header`: notes go below the end marker.
//! Faultgrinder {6}{R}
//! Creature — Elemental, 4/4
//!
//! Trample
//! When this creature enters, destroy target land.
//! Evoke {4}{R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 3847c42eed3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Faultgrinder
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{4}{R}"),
        parts: &[],
    }])
    .card();
