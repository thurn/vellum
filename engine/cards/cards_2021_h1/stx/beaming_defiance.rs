// Generated from the card store by `just card header`: notes go below the end marker.
//! Beaming Defiance {1}{W}
//! Instant
//!
//! Target creature you control gets +2/+2 and gains hexproof until end of turn. (It can't be the
//! target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 683808b5ded1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeamingDefiance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HEXPROOF),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
