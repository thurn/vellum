// Generated from the card store by `just card header`: notes go below the end marker.
//! Helbrute {3}{B}{R}
//! Artifact Creature — Astartes Dreadnought, 5/4
//!
//! Haste
//! Sarcophagus — You may cast this card from your graveyard by exiling another creature card from
//! your graveyard in addition to paying its other costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Helbrute
    .keywords(Keywords::HASTE)
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::exile_other(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
        enters_with: None,
    }])
    .card();
