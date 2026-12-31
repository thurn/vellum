//! The checks of a modal spell or ability: how many modes it lets a player choose, each mode, and
//! what it says besides them.

use super::{Behavior, Checked, Malformed, Scope, both};

impl Scope<'_> {
    /// The checks of a modal ability: its count of modes ([`mode_count_fits`]), its extra
    /// picks' condition and each mode's instructions.
    pub(super) const fn modal(self, modal: &crate::Modal) -> Checked {
        if self.ability.escalation_part().is_some() && (modal.escalates() || !escalate_fits(modal))
        {
            return Err(Malformed::ModeRange);
        }
        // An opponent is asked for one mode, of a spell or ability that says no other choice of
        // modes and no cost of one.
        if self.ability.is_mode_chosen_by_opponent() && !opponent_can_choose(modal) {
            return Err(Malformed::ModeRange);
        }
        // A random mode is picked as a triggered ability is put on the stack.
        if !mode_count_fits(modal)
            || (modal.choose.together && !returns_together(modal))
            || (modal.choose.random
                && !matches!(self.ability.kind(), crate::AbilityKind::Triggered))
        {
            return Err(Malformed::ModeRange);
        }
        let mut checked = match modal.extra {
            Some(extra) => Scope {
                for_a_player: false,
                for_an_object: false,
                for_a_recipient: false,
                in_saved_count: false,
                vote_options: 0,
                voted_for: crate::effect::VotedFor::Nothing,
                ..self
            }
            .condition(&extra.condition),
            None => Ok(()),
        };
        // The spell remembers who chose its mode. An ability on the stack has no place for it.
        let by_mode_chooser = self.ability.is_mode_chosen_by_opponent()
            && matches!(self.ability.kind(), crate::AbilityKind::Spell);
        let mut i = 0;
        while i < modal.modes.len() {
            // The shared instruction is read with the mode's own targets.
            if let Some(shared) = modal.shared {
                checked = both(
                    checked,
                    Scope {
                        ability: &modal.modes[i].checked_in(shared, self.ability),
                        by_mode_chooser,
                        ..self
                    }
                    .ability(),
                );
            }
            checked = both(
                checked,
                Scope {
                    ability: &modal.modes[i].checked_in(modal.modes[i].effect, self.ability),
                    by_mode_chooser,
                    ..self
                }
                .ability(),
            );
            i += 1;
        }
        checked
    }

    /// The checks of what a modal triggered ability says besides its modes: its intervening
    /// "if", the instructions it follows whichever mode was chosen, and the amount that says
    /// how many modes. A modal spell or activated ability has none of these.
    pub(super) const fn around_modes(self) -> Checked {
        if !matches!(self.ability.kind(), crate::AbilityKind::Triggered) {
            return Ok(());
        }
        let outer = Scope {
            for_a_player: false,
            for_an_object: false,
            for_a_recipient: false,
            in_saved_count: false,
            vote_options: 0,
            voted_for: crate::effect::VotedFor::Nothing,
            ..self
        };
        let condition = match self.ability.condition() {
            Some(condition) => outer.condition(condition),
            None => Ok(()),
        };
        let up_to = match self.ability.modes() {
            Some(crate::Modal {
                choose:
                    crate::ModeCount {
                        up_to: Some(amount),
                        ..
                    },
                ..
            }) => outer.amount(amount),
            _ => Ok(()),
        };
        let body = match self.ability.body() {
            Behavior::Data(effect) => match self.effect(effect) {
                Ok(_) => Ok(()),
                Err(malformed) => Err(malformed),
            },
            Behavior::Custom(_) => Ok(()),
        };
        both(both(condition, up_to), body)
    }
}

/// Whether an opponent can choose the mode of `modal` ([`crate::Ability::opponent_chooses_mode`]):
/// it is one mode, which costs nothing more, whatever was chosen before.
const fn opponent_can_choose(modal: &crate::Modal) -> bool {
    let count = modal.choose;
    count.min == 1
        && count.max == 1
        && count.up_to.is_none()
        && count.budget == 0
        && modal.extra.is_none()
        && !(count.x || count.random || count.unchosen || count.or_none)
        && !(count.distinct_targets || count.together)
        && !(modal.spree || modal.tiered || modal.repeat || modal.escalates())
        && !modal.has_mode_costs()
}

/// Whether no mode of `modal` has a target.
const fn no_mode_targets(modal: &crate::Modal) -> bool {
    let mut i = 0;
    while i < modal.modes.len() {
        if !modal.modes[i].targets.is_empty() {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `modal` chooses a number of modes its wording says and a casting can hold
/// ([`Malformed::ModeRange`]). Spree's count is every mode, and it says its own word.
const fn mode_count_fits(modal: &crate::Modal) -> bool {
    let count = modal.choose;
    let modes = modal.modes.len();
    let mut i = 0;
    while i < modes {
        // A budget needs a weight on every mode that it can pay for; a count of modes takes none.
        let pawprints = modal.modes[i].pawprints;
        if pawprints > count.budget || (pawprints == 0 && count.budget != 0) {
            return false;
        }
        i += 1;
    }
    // All a condition may change of one mode at random is who picks it.
    if count.random
        && let Some(extra) = modal.extra
        && (extra.optional || extra.max != count.max)
    {
        return false;
    }
    if count.this_turn && !count.unchosen {
        return false;
    }
    if modal.escalates() && !escalate_fits(modal) {
        return false;
    }
    // "Choose X. You may choose the same mode more than once." says nothing else of its count, and
    // the stack entry has no room for the targets of so many modes.
    if count.x {
        return count.min == 0
            && count.max == crate::ModePicks::MAX_PICKS
            && modal.repeat
            && modal.extra.is_none()
            && !(modal.spree || modal.tiered || modal.escalates() || modal.has_mode_costs())
            && !(count.unchosen || count.or_none || count.distinct_targets)
            && !(count.together || count.random)
            && count.up_to.is_none()
            && count.budget == 0
            && no_mode_targets(modal);
    }
    if modal.spree {
        return count.min == 1 && count.max as usize == modes && count.budget == 0;
    }
    if count.budget != 0 {
        return count.min == 0
            && count.max == count.budget
            && count.budget <= crate::ModePicks::MAX_PICKS
            && modal.repeat
            && !modal.tiered
            && modal.extra.is_none()
            && count.up_to.is_none()
            && !count.unchosen;
    }
    if modal.any_number_if_kicked() {
        // [`crate::Modal::any_if_kicked`]: one mode, or with the extra cost any of them.
        return count.min == 1
            && count.max == 1
            && matches!(
                modal.extra,
                Some(extra) if extra.optional && extra.max as usize == modes
            )
            && !(modal.repeat || modal.tiered || count.unchosen || count.or_none);
    }
    if count.up_to.is_some() {
        return count.min == 0
            && count.max as usize == modes
            && count.max <= crate::ModePicks::MAX_PICKS
            && !(modal.repeat || modal.tiered || count.unchosen);
    }
    // "Choose up to four. You may choose the same mode more than once." is from no mode to
    // the count, of a modal that repeats and says no other clause about its count.
    if count.min == 0 && modal.repeat {
        return count.max > 0
            && count.max <= crate::ModePicks::MAX_PICKS
            && !(modal.tiered
                || count.random
                || count.unchosen
                || count.or_none
                || count.distinct_targets)
            && modal.extra.is_none();
    }
    if count.min == 0 || count.min > count.max || count.max > crate::ModePicks::MAX_PICKS {
        return false;
    }
    // "Each mode must target a different player" says players, one for each mode, and "you may
    // choose" a counted number.
    if count.distinct_targets && !targets_one_player(modal) {
        return false;
    }
    if count.or_none && count.is_range() {
        return false;
    }
    if !count.is_range() {
        return modal.repeat || count.max as usize <= modes;
    }
    // "Choose one or both —" and "Choose one or more —" are the ranges whose wording renders.
    count.min == 1 && count.max as usize == modes && !modal.repeat && !modal.tiered
}

/// Whether every mode of `modal` returns its one target to a hand and says nothing else, so that
/// the chosen modes can be one instruction ([`crate::Modal::together`]).
const fn returns_together(modal: &crate::Modal) -> bool {
    let mut i = 0;
    while i < modal.modes.len() {
        let mode = &modal.modes[i];
        let returns = matches!(mode.effect, crate::Effect::ReturnToHand(crate::Objects::Target(spec))
            if spec.get() == 0);
        if !returns || mode.targets.len() != 1 {
            return false;
        }
        i += 1;
    }
    modal.shared.is_none() && !modal.repeat
}

/// Whether each mode of `modal` has one target, a player.
const fn targets_one_player(modal: &crate::Modal) -> bool {
    let mut i = 0;
    while i < modal.modes.len() {
        let targets = modal.modes[i].targets;
        if targets.len() != 1 || !matches!(targets[0].kind, crate::TargetKind::Player) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether escalate fits `modal`: a spell that chooses "one or more" of modes that each cost
/// nothing of their own ([`crate::Modal::escalating`], [`crate::Ability::modal_escalating`]).
const fn escalate_fits(modal: &crate::Modal) -> bool {
    let mut i = 0;
    while i < modal.modes.len() {
        if !modal.modes[i].cost.is_empty() {
            return false;
        }
        i += 1;
    }
    let count = modal.choose;
    count.is_range()
        && count.min == 1
        && count.up_to.is_none()
        && count.budget == 0
        && modal.extra.is_none()
        && !(modal.spree || modal.tiered || modal.repeat)
}
