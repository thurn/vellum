// Generated from the card store by `just card header`: notes go below the end marker.
//! World Map {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! {3}, {T}, Sacrifice this artifact: Search your library for a land card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Phase draft a01aa2f93aec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
