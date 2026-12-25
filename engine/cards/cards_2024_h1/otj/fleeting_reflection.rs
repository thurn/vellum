// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Reflection {1}{U}
//! Instant
//!
//! Target creature you control gains hexproof until end of turn. Untap that creature. Until end of
//! turn, it becomes a copy of up to one other target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingReflection
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
            become_copy(target(), nth_target(1), Duration::EndOfTurn),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
