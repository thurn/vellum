// Generated from the card store by `just card header`: notes go below the end marker.
//! World Map {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {3}, {T}, Sacrifice this artifact: Search your library for a land card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (unread a01aa2f93aec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldMap
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(you(), Filter::Types(Types::LAND), Found::RevealToHand),
        ),
    ])
    .card();
