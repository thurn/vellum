// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Ultimatum {U}{U}{R}{R}{R}{W}{W}
//! Sorcery
//!
//! Target player gains 5 life, Inspired Ultimatum deals 5 damage to any target, then you draw five
//! cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::InspiredUltimatum
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::player(), TargetSpec::any_target()])
        .effect(&sequence(&[
            gain_life(target_player(), 5),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(5),
            },
            draw(you(), 5),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
