// Generated from the card store by `just card header`: notes go below the end marker.
//! Loran's Escape {W}
//! Instant
//!
//! Target artifact or creature gains hexproof and indestructible until end of turn. Scry 1.
// End of the generated card header.
// Provisional (unread 88b927428b05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoransEscape
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
