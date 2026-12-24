// Generated from the card store by `just card header`: notes go below the end marker.
//! Burnished Hart {3}
//! Artifact Creature — Elk, 2/2
//!
//! {3}, Sacrifice this creature: Search your library for up to two basic land cards, put them onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 181d830922db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnishedHart
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE])).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        }),
    ])
    .card();
