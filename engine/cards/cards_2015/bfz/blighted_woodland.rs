// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Woodland
//! Land
//!
//! {T}: Add {C}.
//! {3}{G}, {T}, Sacrifice this land: Search your library for up to two basic land cards, put them
//! onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft ebd584c687d7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedWoodland
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&Effect::Search {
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
