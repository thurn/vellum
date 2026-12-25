// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Bounty {5}{G}
//! Instant
//!
//! Target player gains 8 life.
//! Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread c2d512ca75d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanBounty
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&gain_life(target_player(), 8)),
        Ability::typecycling(
            mana("{1}{G}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
