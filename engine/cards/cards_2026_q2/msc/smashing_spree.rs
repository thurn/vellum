// Generated from the card store by `just card header`: notes go below the end marker.
//! Smashing Spree {1}{R}
//! Instant
//!
//! Target attacking creature gets +3/+3 and gains trample until end of turn. (It can deal excess
//! combat damage to the player it's attacking.)
// End of the generated card header.
// Provisional (unread 92918efb26cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmashingSpree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
