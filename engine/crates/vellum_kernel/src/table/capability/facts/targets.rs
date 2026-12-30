//! What the targets of an ability need kept of one that has left.
//!
//! Implements: none. Reads target specs; the parent module owns the rules.

use vellum_card::{Ability, Filter, Quality, TargetSpec, TypesOfThat};

use super::super::{Capabilities, Capability};

/// What `ability` needs kept of its targets: its own, or for a modal spell its modes'. Also whether
/// it counts the targets of the spell it triggers on.
pub(super) fn kept_target_facts(ability: &Ability) -> Capabilities {
    let modes = ability.modes().map_or(&[][..], |modal| modal.modes);
    let counted = Capabilities::when(
        ability.counts_spell_targets(),
        Capability::CountsSpellTargets,
    );
    (modes.iter())
        .map(|mode| mode.targets)
        .fold(counted | facts_of(ability.targets()), |found, targets| {
            found | facts_of(targets)
        })
}

/// [`kept_target_facts`] of one list of targets.
fn facts_of(targets: &[TargetSpec]) -> Capabilities {
    let sharing = Capabilities::when(
        targets.iter().any(compares_kept_targets),
        Capability::SharingTargets,
    );
    // "From an enchantment source" and "from a colorless source" read the source of an ability on the
    // stack, which may have left since (see CR 608.2h).
    sharing
        | Capabilities::when(
            targets.iter().any(reads_source_types),
            Capability::ReadsSourceStats,
        )
        // "Of the other type" than the spell cast, which may have been countered since.
        | Capabilities::when(
            (targets.iter()).any(|spec| matches!(spec.types_of_that, TypesOfThat::OtherOf(_))),
            Capability::ReadsDepartedTriggeringSpell,
        )
        | targets.iter().fold(Capabilities::NONE, |found, spec| {
            found
                | Capabilities::when(
                    spec.blocked_this_turn_by_target.is_some(),
                    Capability::ReadsWhatBlocked,
                )
                | Capabilities::when(
                    spec.blocked_this_turn_by_target.is_some(),
                    Capability::BlockDeclarationRules,
                )
        })
}

/// Whether `spec` compares its targets in a way that still reads one that has left: by creature
/// type, by card type, by mana value or by controller.
fn compares_kept_targets(spec: &TargetSpec) -> bool {
    spec.sharing.is_some()
        || spec.no_shared_type
        || spec.different == Some(Quality::Controller)
        // "That player", or the card types or mana value of "it", are read of a first target that has left.
        || spec.follows().is_some()
}

/// Whether `spec` targets an ability by the card types, supertypes or colors of its source.
fn reads_source_types(spec: &TargetSpec) -> bool {
    let parts = if let Filter::All(parts) = spec.filter {
        parts
    } else {
        core::slice::from_ref(&spec.filter)
    };
    // In "target triggered ability or colorless spell", only the spell has to be
    // colorless. Neither mixed target kind tests the source's types or colors.
    spec.kind.abilities().is_some()
        && !spec.kind.spells()
        && parts.iter().any(|part| {
            matches!(
                part,
                Filter::Types(_) | Filter::Supertypes(_) | Filter::Colorless
            )
        })
}
