// Generated from the card store by `just card header`: notes go below the end marker.
//! Traumatic Visions {3}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 605bc4e19ce4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraumaticVisions
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
        Ability::typecycling(
            mana("{1}{U}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
