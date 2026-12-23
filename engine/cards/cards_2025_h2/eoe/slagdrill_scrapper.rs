// Generated from the card store by `just card header`: notes go below the end marker.
//! Slagdrill Scrapper {R}
//! Artifact Creature — Robot Scout, 1/2
//!
//! {2}, {T}, Sacrifice another artifact or land: Draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlagdrillScrapper
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT.union(Types::LAND))),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
