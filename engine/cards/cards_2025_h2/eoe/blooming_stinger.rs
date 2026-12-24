// Generated from the card store by `just card header`: notes go below the end marker.
//! Blooming Stinger {1}{G}
//! Creature — Plant Scorpion, 2/2
//!
//! Deathtouch
//! When this creature enters, another target creature you control gains deathtouch until end of
//! turn.
// End of the generated card header.
// Provisional (unread 816280a02385, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloomingStinger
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
