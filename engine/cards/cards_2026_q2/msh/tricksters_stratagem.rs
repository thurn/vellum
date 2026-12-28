// Generated from the card store by `just card header`: notes go below the end marker.
//! Trickster's Stratagem {3}{U}
//! Sorcery
//!
//! The owner of target creature an opponent controls puts it into their library second from the top
//! or on the bottom. Then up to one target creature you control connives. (Draw a card, then
//! discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrickstersStratagem
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
            TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
        ])
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::FromTopOrBottom(2)),
            Effect::Keyword(&KeywordEffect::Connive {
                objects: nth_target(1),
                count: Amount::Fixed(1),
            }),
        ]))])
    .card();
