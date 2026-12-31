// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebound {1}{U}
//! Instant
//!
//! Change the target of target spell that targets only a player. The new target must be a player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TARGETS_ONLY_A_PLAYER: Filter = Filter::Targets {
    what: &Recipients::Players(Players::EachPlayer),
    only: true,
};

pub static CARD: CardDef = Printed::Rebound
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, TARGETS_ONLY_A_PLAYER))
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeTheTargetToPlayer,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
