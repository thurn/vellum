// Generated from the card store by `just card header`: notes go below the end marker.
//! Devil's Play {X}{R}
//! Sorcery
//!
//! Devil's Play deals X damage to any target.
//! Flashback {X}{R}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DevilsPlay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{X}{R}{R}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
