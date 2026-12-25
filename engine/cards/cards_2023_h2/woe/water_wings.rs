// Generated from the card store by `just card header`: notes go below the end marker.
//! Water Wings {1}{U}
//! Instant
//!
//! Until end of turn, target creature you control has base power and toughness 4/4 and gains flying
//! and hexproof. (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 4fb3ecc6a1e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterWings
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HEXPROOF)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
