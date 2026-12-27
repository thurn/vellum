// Generated from the card store by `just card header`: notes go below the end marker.
//! Fork in the Road {1}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards and reveal them. Put one into your hand and
//! the other into your graveyard. Then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForkInTheRoad
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(2),
        found: Found::Split {
            first: PutTo::Hand { reveal: true },
            rest: PutTo::Graveyard,
        },
    })])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
