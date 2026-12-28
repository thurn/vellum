// Generated from the card store by `just card header`: notes go below the end marker.
//! Sickening Shoal {X}{B}{B}
//! Instant — Arcane
//!
//! You may exile a black card with mana value X from your hand rather than pay this spell's mana
//! cost.
//! Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SickeningShoal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))
        .x_from_cost()])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::All(&[Filter::Colors(Colors::BLACK), mana_value_is_x()]),
        )],
    }])
    .card();
