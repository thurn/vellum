// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Shoal {X}{R}{R}
//! Instant — Arcane
//!
//! You may exile a red card with mana value X from your hand rather than pay this spell's mana
//! cost.
//! Target creature gets +X/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingShoal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))
        .x_from_cost()])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::All(&[Filter::Colors(Colors::RED), mana_value_is_x()]),
        )],
    }])
    .card();
