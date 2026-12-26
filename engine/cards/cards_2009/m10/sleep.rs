// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleep {2}{U}{U}
//! Sorcery
//!
//! Tap all creatures target player controls. Those creatures don't untap during that player's next
//! untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All creatures target player controls".
const THEIRS: Objects =
    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::Sleep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::TapAndSkipUntapOf {
                objects: THEIRS,
                player: target_player(),
            },
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
