// Generated from the card store by `just card header`: notes go below the end marker.
//! Enter the Avatar State {W}
//! Instant — Lesson
//!
//! Until end of turn, target creature you control becomes an Avatar in addition to its other types
//! and gains flying, first strike, lifelink, and hexproof. (A creature with hexproof can't be the
//! target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterTheAvatarState
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::AddSubtype(Subtype::Avatar),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::FIRST_STRIKE)
                        .union(Keywords::LIFELINK)
                        .union(Keywords::HEXPROOF),
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
