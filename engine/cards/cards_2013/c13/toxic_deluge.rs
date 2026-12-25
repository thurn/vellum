// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Deluge {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay X life.
//! All creatures get -X/-X until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicDeluge
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature()),
        &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();
