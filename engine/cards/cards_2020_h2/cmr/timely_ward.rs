// Generated from the card store by `just card header`: notes go below the end marker.
//! Timely Ward {2}{W}
//! Enchantment — Aura
//!
//! You may cast this spell as though it had flash if it targets a commander.
//! Enchant creature
//! Enchanted creature has indestructible.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it targets a commander."
static TARGETS_A_COMMANDER: Condition = Condition::Is(
    this(),
    Filter::Targets {
        what: &Recipients::Permanents(permanents(Filter::Commander)),
        only: false,
    },
);

pub static CARD: CardDef = Printed::TimelyWard
    .flash_if(&TARGETS_A_COMMANDER)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
