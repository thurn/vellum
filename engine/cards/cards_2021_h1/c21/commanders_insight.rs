// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander's Insight {X}{U}{U}{U}
//! Instant
//!
//! Target player draws X cards plus an additional card for each time they've cast a commander from
//! the command zone this game.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CommandersInsight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Draw {
            player: Players::Target(SpecIx::new(0)),
            count: Amount::Sum(
                &Amount::X,
                &Amount::CommanderCasts(Players::Target(SpecIx::new(0))),
            ),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
