// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolver Thrull {3}{W}
//! Creature — Thrull Cleric, 2/3
//!
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, destroy target enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

pub static CARD: CardDef = Printed::AbsolverThrull
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
