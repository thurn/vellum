// Generated from the card store by `just card header`: notes go below the end marker.
//! Wickerfolk Indomitable {3}{B}
//! Artifact Creature — Scarecrow, 4/3
//!
//! You may cast this card from your graveyard by paying 2 life and sacrificing an artifact or
//! creature in addition to paying its other costs.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickerfolkIndomitable
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[
            CostPart::Life(2),
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ])),
        ],
        enters_with: None,
    }])
    .card();
