// Generated from the card store by `just card header`: notes go below the end marker.
//! Armillary Sphere {2}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for up to two basic land cards, reveal
//! them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 2cd0de12d540, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmillarySphere
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(2),
                found: Found::RevealToHand,
            },
        ),
    ])
    .card();
