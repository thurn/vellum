//! The modal spells and abilities whose modes the casting steps can choose.
//!
//! Implements: none. Checks whether the engine supports a card definition's modes.

use vellum_card::{Ability, AbilityKind, Chosen, CostAction, CostPart, Measure, Zone};

use super::Unpayable;

/// Whether the ability is a kind the casting steps choose modes for: an instant's or a
/// sorcery's spell ability, or an activated or triggered ability with no mode costs (see
/// CR 700.2a and see CR 700.2b). An activated one may announce the X of its cost, once its mode is
/// chosen (see CR 602.2b). A triggered ability may choose more modes
/// on a condition, as "choose one. If it was kicked, choose both instead" says, but an activated
/// one may not. Only a triggered ability may choose "up to" an amount, and a spell up to a number, and it may not repeat a
/// mode, since its stack entry keeps a bit for each ([`crate::stack::TriggerModes`]). A triggered
/// or an activated ability, whose source remembers its modes
/// ([`crate::State::modes_chosen_before`]), may choose among those that haven't been chosen. Only
/// a spell has a budget of pawprints (see CR 700.2i).
fn modal_kind_supported(
    face: &vellum_card::Face,
    ability: &Ability,
    modal: &vellum_card::Modal,
) -> bool {
    let counted = modal.choose.up_to.is_none() || modal.any_number_if_kicked();
    let plain = counted && !modal.choose.unchosen;
    let uncosted = !modal.tiered && !modal.spree && !modal.has_mode_costs();
    match ability.kind() {
        // "Choose up to two": a spell reads no amount, and one that chose no mode remembers none,
        // so its modes would be asked for again after its X.
        AbilityKind::Spell if modal.choose.x => face.is_instant_or_sorcery() && face.cost.x > 0,
        AbilityKind::Spell => {
            let up_to_number = modal.choose.up_to_number().is_some()
                && modal.extra.is_none()
                && !modal.has_mode_costs()
                && face.cost.x == 0;
            (plain || up_to_number) && face.is_instant_or_sorcery()
        }
        AbilityKind::Activated => {
            counted
                && uncosted
                && modal.extra.is_none()
                && modal.choose.budget == 0
                && !modal.choose.x
                && !(modal.repeat && modal.choose.unchosen)
        }
        AbilityKind::Triggered => {
            uncosted
                && (plain || modal.extra.is_none())
                && !modal.repeat
                && modal.choose.budget == 0
        }
        AbilityKind::Mana
        | AbilityKind::Static
        | AbilityKind::Replacement
        | AbilityKind::ManaChange => false,
    }
}

/// Whether the casting steps can pay the part of an escalate cost that is not mana, if `ability`
/// has one: cards discarded from the hand or permanents tapped, one for each mode beyond the
/// first, of a spell that announces no X.
fn escalation_supported(face: &vellum_card::Face, ability: &Ability) -> bool {
    let Some(part) = ability.escalation_part() else {
        return true;
    };
    ability.kind() == AbilityKind::Spell
        && face.cost.x == 0
        && face.casting.iter().all(|option| option.cost().x == 0)
        && matches!(
            part,
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    measure: Measure::Count(1),
                    ..
                },
            ) | CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1),
                    ..
                },
            )
        )
}

/// The most targets a choice of `modal`'s modes within its budget of pawprints can have, where
/// the mode at each printed place has `counts` of them: 0 where modes are counted. For each
/// number of pawprints up to the budget, the best choice ends with some mode that fits.
fn most_targets_within_budget(modal: &vellum_card::Modal, counts: &[usize]) -> usize {
    let budget = usize::from(modal.choose.budget.min(vellum_card::ModePicks::MAX_PICKS));
    let mut most = [0; vellum_card::ModePicks::MAX_PICKS as usize + 1];
    for spent in 1..=budget {
        most[spent] = (modal.modes.iter().zip(counts))
            .filter(|(mode, _)| (1..=spent).contains(&usize::from(mode.pawprints)))
            .map(|(mode, targets)| targets + most[spent - usize::from(mode.pawprints)])
            .fold(most[spent - 1], usize::max);
    }
    most[budget]
}

/// The targets that a spec counts toward the most that a choice of modes can have. "Any number of"
/// counts as one, for its place among the modes' specs: however many are chosen, a list with no
/// room for them moves the game to the layout that has it, as for an ability without modes.
fn counted_targets(spec: &vellum_card::TargetSpec) -> usize {
    if spec.optional && spec.count == u8::MAX {
        1
    } else {
        usize::from(spec.count)
    }
}

/// A modal spell must fit the packed mode picks and the stack entry's target list.
pub(super) fn check_modes(
    face: &vellum_card::Face,
    ability: &Ability,
    modal: &vellum_card::Modal,
) -> Result<(), Unpayable> {
    use vellum_card::ModePicks;
    // A spree spell's count is every mode, of which the casting steps choose at most
    // `MAX_PICKS`.
    let max_choose = modal
        .extra
        .map_or(modal.choose.max, |extra| extra.max)
        .min(ModePicks::MAX_PICKS);
    if (modal.tiered
        && (modal.choose != vellum_card::ModeCount::ONE || modal.repeat || modal.extra.is_some()))
        // The casting steps announce X and Phyrexian life from the face's costs.
        // A mode currently supplies only fixed mana that needs no separate announcement.
        || (modal.has_mode_costs()
            && (face.cost.x != 0
                || face.cost.phyrexian() != 0
                || face.casting.iter().any(|option| {
                    option.cost().x != 0 || option.cost().phyrexian() != 0
                        || matches!(option, vellum_card::CastingOption::Replicate { .. })
                })))
        // Escalate's cost is fixed mana too.
        || modal.escalate.x != 0
        || modal.escalate.phyrexian() != 0
        // A spell that chose no mode remembers none, so its modes would be asked for again after
        // its X.
        || (modal.choose.budget != 0
            && (modal.spree || modal.has_mode_costs() || face.cost.x != 0))
        || (modal.any_number_if_kicked() && face.cost.x != 0)
        || !modal_kind_supported(face, ability, modal)
        || !escalation_supported(face, ability)
        || !ability.targets().is_empty()
        || !(2..=ModePicks::MAX_MODES).contains(&modal.modes.len())
        // A triggered ability on the stack keeps its modes and one more fact in eight bits
        // (`TriggerModes`).
        || (ability.trigger().is_some() && modal.modes.len() >= ModePicks::MAX_MODES - 1)
        || (!modal.spree && !(1..=ModePicks::MAX_PICKS).contains(&modal.choose.max))
        || (!modal.repeat && usize::from(modal.choose.max) > modal.modes.len())
        || modal.extra.is_some_and(|extra| {
            extra.max < modal.choose.max
                || extra.max > ModePicks::MAX_PICKS
                || (!modal.repeat && usize::from(extra.max) > modal.modes.len())
        })
    {
        return Err(Unpayable::Modes);
    }
    // The instruction the modes share is carried out with each mode's own targets, so every
    // mode has as many, and it starts no rule change, which only a mode may.
    if modal.shared.is_some_and(|shared| {
        let targets = modal.modes[0].targets.len();
        shared.starts().is_some() || modal.modes.iter().any(|mode| mode.targets.len() != targets)
    }) {
        return Err(Unpayable::Modes);
    }
    let mut counts = [0; ModePicks::MAX_MODES];
    for (mode, count) in modal.modes.iter().zip(&mut counts) {
        // A target spec must have room for its choices. Forbidding empty specs also
        // bounds the number of specs by the number of targets. Every rule change a mode
        // starts is numbered by `Ability::try_for_each_rule`.
        if mode.targets.iter().any(|spec| spec.count == 0)
            || mode.cost.x != 0
            || mode.cost.phyrexian() != 0
        {
            return Err(Unpayable::Modes);
        }
        *count = mode.targets.iter().map(counted_targets).sum();
    }
    let within_budget = most_targets_within_budget(modal, &counts);
    counts.sort_unstable_by(|a, b| b.cmp(a));
    let choose = usize::from(max_choose);
    let max_targets = if modal.choose.budget != 0 {
        within_budget
    } else if modal.repeat {
        choose * counts[0]
    } else {
        counts[..choose].iter().sum()
    };
    if max_targets > crate::stack::TARGETS {
        return Err(Unpayable::Modes);
    }
    Ok(())
}
