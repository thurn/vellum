// Generated from the card store by `just card header`: notes go below the end marker.
//! Nourishing Shoal {X}{G}{G}
//! Instant — Arcane
//!
//! You may exile a green card with mana value X from your hand rather than pay this spell's mana
//! cost.
//! You gain X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NourishingShoal
    .abilities(&[Ability::spell()
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        })
        .x_from_cost()])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::All(&[Filter::Colors(Colors::GREEN), mana_value_is_x()]),
        )],
    }])
    .card();
