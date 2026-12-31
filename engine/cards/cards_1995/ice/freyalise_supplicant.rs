// Generated from the card store by `just card header`: notes go below the end marker.
//! Freyalise Supplicant {1}{G}
//! Creature — Human Cleric, 1/1
//!
//! {T}, Sacrifice a red or white creature: This creature deals damage to any target equal to half
//! the sacrificed creature's power, rounded down.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const HALF_POWER: Amount = Amount::Half {
    of: &Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    round_up: false,
};

pub static CARD: CardDef = Printed::FreyaliseSupplicant
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]),
        ])),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: HALF_POWER,
    })])
    .card();
