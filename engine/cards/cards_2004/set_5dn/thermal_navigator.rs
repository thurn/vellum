// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermal Navigator {3}
//! Artifact Creature — Construct, 2/2
//!
//! Sacrifice an artifact: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread ad3ce3022b2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThermalNavigator
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
