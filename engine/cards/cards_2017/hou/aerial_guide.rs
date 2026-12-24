// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Guide {2}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! Whenever this creature attacks, another target attacking creature gains flying until end of
//! turn.
// End of the generated card header.
// Provisional (unread 8b2049875239, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialGuide
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
