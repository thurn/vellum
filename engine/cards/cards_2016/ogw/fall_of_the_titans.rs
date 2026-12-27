// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the Titans {X}{X}{R}
//! Instant
//!
//! Surge {X}{R} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Fall of the Titans deals X damage to each of up to two targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FallOfTheTitans
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 2))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{X}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
