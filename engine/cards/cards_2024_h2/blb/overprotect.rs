// Generated from the card store by `just card header`: notes go below the end marker.
//! Overprotect {1}{G}
//! Instant
//!
//! Target creature you control gets +3/+3 and gains trample, hexproof, and indestructible until end
//! of turn.
// End of the generated card header.
// Provisional (unread ba5a37c45493, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overprotect
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(
                    Keywords::TRAMPLE
                        .union(Keywords::HEXPROOF)
                        .union(Keywords::INDESTRUCTIBLE),
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
