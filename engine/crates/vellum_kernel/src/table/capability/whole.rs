//! The capabilities found from what the whole game can do, once those of each face are known.
//!
//! Implements: none. Finds the mechanics a game's cards can use together.

use vellum_card::Governed;

use super::{Capabilities, Capability};
use crate::event::{EventKind, Listens, ReplacementKind, Replaces};
use crate::rule_changes::{RuleChanges, RuleKind};

pub(in crate::table) fn before_state_actions(
    capabilities: Capabilities,
    listens: Listens,
) -> Capabilities {
    let special = Capability::Ascend.bit()
        | Capability::StaticControl.bit()
        | Capability::Dungeons.bit()
        | Capability::CounterAnnihilation.bit()
        | Capability::BoundDurations.bit()
        | Capability::Soulbond.bit()
        | Capability::DayNight.bit()
        | Capability::Speed.bit();
    Capabilities::when(
        listens.hears(EventKind::State)
            || listens.hears(EventKind::ControlChanged)
            || capabilities.intersects(special),
        Capability::BeforeStateActions,
    )
}

pub(in crate::table) fn life_gain_rules(
    capabilities: Capabilities,
    changes: &RuleChanges,
    replaces: Replaces,
) -> Capabilities {
    Capabilities::when(
        capabilities.contains(Capability::LifeGained)
            || !changes.of_kind(RuleKind::Player).is_empty()
            || replaces.replaces(ReplacementKind::LifeGain),
        Capability::LifeGainRules,
    )
}

/// Whether some rule in the game changes what a spell costs by what it targets, found once here
/// because every cast the rules list asks.
pub(in crate::table) fn target_prices(changes: &RuleChanges) -> Capabilities {
    let priced = changes.of_kind(RuleKind::SpellCost).iter().any(|id| {
        matches!(
            changes.get(id).what,
            Governed::SpellCosts { spells, .. } if spells.reads_spell_targets()
        )
    });
    Capabilities::when(priced, Capability::PricesByTargets)
}
