// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Rage {4}{R}
//! Instant — Arcane
//!
//! As an additional cost to cast this spell, you may sacrifice any number of Spirits.
//! Target creature gets +3/+0 until end of turn. For each Spirit sacrificed this way, that creature
//! gets an additional +3/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "+3/+0", and "an additional +3/+0" for each Spirit sacrificed.
const POWER: Amount = Amount::Plus(
    3,
    &Amount::Times(3, &Amount::Count(&Objects::Paid(CostAction::Sacrifice))),
);

pub static CARD: CardDef = Printed::DevouringRage
    .additional_cost(&[CostPart::sacrifice_any_number(Filter::Subtype(
        Subtype::Spirit,
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&POWER, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .card();
