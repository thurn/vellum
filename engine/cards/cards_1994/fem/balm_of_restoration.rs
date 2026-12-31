// Generated from the card store by `just card header`: notes go below the end marker.
//! Balm of Restoration {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Choose one —
//! • You gain 2 life.
//! • Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalmOfRestoration
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &Modal::choose_one(&[
            Mode::new(&gain_life(you(), 2), &[]),
            Mode::new(
                &prevent_next_damage_to_any_target(2),
                &[TargetSpec::any_target()],
            ),
        ]),
    )])
    .card();
