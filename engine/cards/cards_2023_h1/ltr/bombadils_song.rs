// Generated from the card store by `just card header`: notes go below the end marker.
//! Bombadil's Song {1}{G}
//! Instant
//!
//! Target creature you control gets +1/+1 and gains hexproof until end of turn. The Ring tempts
//! you. (A creature with hexproof can't be the target of spells or abilities your opponents
//! control.)
// End of the generated card header.
// Provisional (unread b25575d89003, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BombadilsSong
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::HEXPROOF),
                ],
                Duration::EndOfTurn,
            ),
            ring_tempts(you()),
        ]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
