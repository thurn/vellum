// Generated from the card store by `just card header`: notes go below the end marker.
//! Pegasus Courser {2}{W}
//! Creature — Pegasus, 1/3
//!
//! Flying
//! Whenever this creature attacks, another target attacking creature gains flying until end of
//! turn.
// End of the generated card header.
// Provisional (unread 36e668cd2d4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PegasusCourser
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
