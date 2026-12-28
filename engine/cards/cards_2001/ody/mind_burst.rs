// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Burst {1}{B}
//! Sorcery
//!
//! Target player discards X cards, where X is one plus the number of cards named Mind Burst in all
//! graveyards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindBurst
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Plus(
                1,
                &Amount::Count(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Named("Mind Burst"),
                }),
            ),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
