// Generated from the card store by `just card header`: notes go below the end marker.
//! Chill Haunting {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, exile X creature cards from your graveyard.
//! Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillHaunting
    .additional_cost(&[CostPart::exile_x_from_graveyard(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))])
    .card();
