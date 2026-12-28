// Generated from the card store by `just card header`: notes go below the end marker.
//! Call for Blood {4}{B}
//! Instant — Arcane
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Target creature gets -X/-X until end of turn, where X is the sacrificed creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const POWER: Amount = Amount::Power(Objects::Paid(CostAction::Sacrifice));

pub static CARD: CardDef = Printed::CallForBlood
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .where_x()
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&POWER, &POWER)],
            Duration::EndOfTurn,
        ))])
    .card();
