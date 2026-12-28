// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Salvo {R}
//! Instant
//!
//! Blazing Salvo deals 3 damage to target creature unless that creature's controller has Blazing
//! Salvo deal 5 damage to them.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingSalvo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&first_willing(
            controller_of(target()),
            &deal_damage_to(Players::ThatPlayer, 5),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
