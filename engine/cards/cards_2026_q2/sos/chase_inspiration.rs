// Generated from the card store by `just card header`: notes go below the end marker.
//! Chase Inspiration {U}
//! Instant
//!
//! Target creature you control gets +0/+3 and gains hexproof until end of turn. (It can't be the
//! target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread d8be98a9fefd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaseInspiration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(0, 3),
                Modification::AddKeywords(Keywords::HEXPROOF),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
