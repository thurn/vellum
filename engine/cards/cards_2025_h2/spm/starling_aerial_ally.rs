// Generated from the card store by `just card header`: notes go below the end marker.
//! Starling, Aerial Ally {4}{W}
//! Legendary Creature — Human Hero, 3/4
//!
//! Flying
//! When Starling enters, another target creature you control gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 6a8cd3227915, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarlingAerialAlly
    .keywords(Keywords::FLYING)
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
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
