// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium Astrolabe {2}{U}
//! Artifact
//!
//! Flash
//! {B}, {T}, Sacrifice an artifact: Draw a card.
// End of the generated card header.
// Phase draft a47f6ab4b53f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtheriumAstrolabe
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
