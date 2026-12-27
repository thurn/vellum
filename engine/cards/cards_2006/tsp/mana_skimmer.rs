// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Skimmer {3}{B}
//! Creature — Leech, 2/2
//!
//! Flying
//! Whenever this creature deals damage to a player, tap target land that player controls. That land
//! doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaSkimmer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
