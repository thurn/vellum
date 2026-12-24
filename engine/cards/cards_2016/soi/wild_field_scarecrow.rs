// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild-Field Scarecrow {3}
//! Artifact Creature — Scarecrow, 1/4
//!
//! Defender
//! {2}, Sacrifice this creature: Search your library for up to two basic land cards, reveal them,
//! put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 1ac86f0ae19f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildFieldScarecrow
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::RevealToHand,
        }),
    ])
    .card();
