// Generated from the card store by `just card header`: notes go below the end marker.
//! Scheming Symmetry {B}
//! Sorcery
//!
//! Choose two target players. Each of them searches their library for a card, then shuffles and
//! puts that card on top.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SchemingSymmetry
    .abilities(&[Ability::spell()
        .target(&TargetSpec {
            count: 2,
            ..TargetSpec::player()
        })
        .effect(&for_each_player(
            target_player(),
            &search(that_player(), Filter::Any, Found::OnTopAfterShuffle),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
