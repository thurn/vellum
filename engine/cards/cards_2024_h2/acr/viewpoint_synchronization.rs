// Generated from the card store by `just card header`: notes go below the end marker.
//! Viewpoint Synchronization {4}{G}
//! Sorcery
//!
//! Freerunning {2}{G} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Search your library for up to three basic land cards and reveal them. Put two of them onto the
//! battlefield tapped and the other into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViewpointSynchronization
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Types(Types::LAND),
        ]),
        count: Amount::Fixed(3),
        found: Found::SplitMany {
            count: 2,
            first: PutTo::Battlefield { tapped: true },
            rest: PutTo::Hand { reveal: true },
        },
    })])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{2}{G}"),
    )])
    .card();
