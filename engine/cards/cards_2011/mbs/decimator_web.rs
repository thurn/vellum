// Generated from the card store by `just card header`: notes go below the end marker.
//! Decimator Web {4}
//! Artifact
//!
//! {4}, {T}: Target opponent loses 2 life, gets a poison counter, then mills six cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecimatorWeb
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                add_player_counters(target_player(), CounterKind::Poison, 1),
                mill(target_player(), 6),
            ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
