// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Scorpion {1}{G}
//! Creature — Scorpion, 1/1
//!
//! Deathtouch
//! When this creature enters, another target creature you control gains deathtouch until end of
//! turn.
// End of the generated card header.
// Provisional (unread f5823e3d868b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicScorpion
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .card();
