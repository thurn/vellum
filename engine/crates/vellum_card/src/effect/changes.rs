//! Find the mana changes, damage changes and lasting replacements an effect's instructions make,
//! by their place in it.

use super::Effect;
use super::traversal::Branches;
use crate::{Ability, Behavior};

impl Effect {
    /// The `part`-th [`Effect::ChangeMana`] instruction inside this effect in pre-order traversal.
    pub fn mana_change_at(&self, part: u8) -> Option<&'static crate::ManaChange> {
        let mut seen = 0u8;
        self.find_mana_change(&mut |change| {
            let found = seen == part;
            seen = seen.saturating_add(1);
            found.then_some(change)
        })
    }

    /// The pre-order index of `target` (by pointer identity) among the [`Effect::ChangeMana`]
    /// instructions inside this effect.
    pub fn mana_change_part(&self, target: &'static crate::ManaChange) -> Option<u8> {
        let mut seen = 0u8;
        self.find_mana_change(&mut |change| {
            let index = seen;
            seen = seen.saturating_add(1);
            core::ptr::eq(change, target).then_some(index)
        })
    }

    fn find_mana_change<T>(
        &self,
        visit: &mut impl FnMut(&'static crate::ManaChange) -> Option<T>,
    ) -> Option<T> {
        if let Effect::ChangeMana { change, .. } = *self
            && let Some(found) = visit(change)
        {
            return Some(found);
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                for effect in effects {
                    if let Some(found) = effect.find_mana_change(visit) {
                        return Some(found);
                    }
                }
                None
            }
            Branches::If {
                then, otherwise, ..
            } => then
                .find_mana_change(visit)
                .or_else(|| otherwise.and_then(|e| e.find_mana_change(visit))),
            Branches::FirstWilling(accept, decline) => accept
                .find_mana_change(visit)
                .or_else(|| decline.find_mana_change(visit)),
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.find_mana_change(visit),
            Branches::Repeat { body, action, .. } => body
                .find_mana_change(visit)
                .or_else(|| action.and_then(|action| action.find_mana_change(visit))),
            Branches::Table(zero_or_less, rows) => zero_or_less
                .iter()
                .chain(rows.iter().flat_map(|row| row.effect))
                .find_map(|effect| effect.find_mana_change(visit)),
            Branches::Flips(outcomes) => {
                (outcomes.into_iter()).find_map(|effect| effect.find_mana_change(visit))
            }
            Branches::Single => None,
        }
    }
}

impl Ability {
    /// Whether `test` holds of an instruction of this ability: of its effect, of what its modes
    /// share or of one of its modes.
    fn any_instruction(&self, test: &impl Fn(&Effect) -> bool) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.any(test))
            || self.modes().is_some_and(|modal| {
                modal.shared.is_some_and(|shared| shared.any(test))
                    || modal.modes.iter().any(|mode| mode.effect.any(test))
            })
    }

    /// The place of the [`Effect::ReplaceDamage`] of `target` (by pointer identity) among those
    /// in this ability, those of its modes included, in pre-order.
    pub fn damage_change_part(&self, target: &'static crate::DamageMatch) -> Option<u8> {
        let seen = std::cell::Cell::new(0u8);
        self.any_instruction(&|instruction| {
            let Effect::ReplaceDamage { matching, .. } = *instruction else {
                return false;
            };
            let found = core::ptr::eq(matching, target);
            seen.set(seen.get().saturating_add(u8::from(!found)));
            found
        })
        .then(|| seen.get())
    }

    /// What the [`Effect::ReplaceDamage`] at `part` ([`Ability::damage_change_part`]) matches, and
    /// what happens instead.
    pub fn damage_change_at(
        &self,
        part: u8,
    ) -> Option<(&'static crate::DamageMatch, crate::Rewrite)> {
        let (seen, found) = (std::cell::Cell::new(0u8), std::cell::Cell::new(None));
        self.any_instruction(&|instruction| {
            if let Effect::ReplaceDamage {
                matching, rewrite, ..
            } = *instruction
            {
                if seen.get() == part {
                    found.set(Some((matching, rewrite)));
                    return true;
                }
                seen.set(seen.get().saturating_add(1));
            }
            false
        });
        found.get()
    }

    /// The place of the [`Effect::ReplaceUntil`] of `target` (by pointer identity) among the
    /// instructions in this ability that start a lasting replacement, those of its modes included,
    /// in pre-order.
    pub fn lasting_replacement_part(&self, target: &'static crate::Replacement) -> Option<u8> {
        self.lasting_part(&|instruction| {
            matches!(instruction, Effect::ReplaceUntil { replacement, .. }
                if core::ptr::eq(*replacement, target))
        })
    }

    /// The replacement of the [`Effect::ReplaceUntil`] at `part`
    /// ([`Ability::lasting_replacement_part`]), or none if the instruction there is a
    /// [`crate::KeywordEffect::NextResolveToHand`].
    pub fn lasting_replacement_at(&self, part: u8) -> Option<&'static crate::Replacement> {
        if let Effect::ReplaceUntil { replacement, .. } = self.lasting_at(part)? {
            Some(replacement)
        } else {
            None
        }
    }

    /// The place of the first instruction that `is` accepts among those that start a lasting
    /// replacement. Both kinds are counted together, so one number names one instruction.
    pub(super) fn lasting_part(&self, is: &dyn Fn(&Effect) -> bool) -> Option<u8> {
        let seen = std::cell::Cell::new(0u8);
        self.any_instruction(&|instruction| {
            if !starts_a_lasting_replacement(instruction) {
                return false;
            }
            let found = is(instruction);
            seen.set(seen.get().saturating_add(u8::from(!found)));
            found
        })
        .then(|| seen.get())
    }

    /// The instruction at `part` ([`Ability::lasting_part`]).
    pub(super) fn lasting_at(&self, part: u8) -> Option<Effect> {
        let (seen, found) = (std::cell::Cell::new(0u8), std::cell::Cell::new(None));
        self.any_instruction(&|instruction| {
            if starts_a_lasting_replacement(instruction) {
                if seen.get() == part {
                    found.set(Some(*instruction));
                    return true;
                }
                seen.set(seen.get().saturating_add(1));
            }
            false
        });
        found.get()
    }

    /// The place of the [`Effect::ReplaceNextDraw`] that has `target` happen instead (by pointer
    /// identity) among those in this ability, those of its modes included, in pre-order.
    pub fn next_draw_part(&self, target: &'static Effect) -> Option<u8> {
        let seen = std::cell::Cell::new(0u8);
        self.any_instruction(&|instruction| {
            let Effect::ReplaceNextDraw { instead, .. } = *instruction else {
                return false;
            };
            let found = core::ptr::eq(instead, target);
            seen.set(seen.get().saturating_add(u8::from(!found)));
            found
        })
        .then(|| seen.get())
    }

    /// What the [`Effect::ReplaceNextDraw`] at `part` ([`Ability::next_draw_part`]) has happen
    /// instead of the draw, whether it replaces one draw or each.
    pub fn next_draw_at(&self, part: u8) -> Option<&'static Effect> {
        let (seen, found) = (std::cell::Cell::new(0u8), std::cell::Cell::new(None));
        self.any_instruction(&|instruction| {
            if let Effect::ReplaceNextDraw { instead, .. } = *instruction {
                if seen.get() == part {
                    found.set(Some(instead));
                    return true;
                }
                seen.set(seen.get().saturating_add(1));
            }
            false
        });
        found.get()
    }
}

impl Ability {
    /// The place of the [`crate::NextTime::LoseGame`] that has `target` happen instead (by pointer
    /// identity) among those in this ability, those of its modes included, in pre-order.
    pub fn next_loss_part(&self, target: &'static Effect) -> Option<u8> {
        let seen = std::cell::Cell::new(0u8);
        self.any_instruction(&|instruction| {
            let Some(instead) = instruction.next_loss() else {
                return false;
            };
            let found = core::ptr::eq(instead, target);
            seen.set(seen.get().saturating_add(u8::from(!found)));
            found
        })
        .then(|| seen.get())
    }

    /// What the [`crate::NextTime::LoseGame`] at `part` ([`Ability::next_loss_part`]) has happen
    /// instead of the loss.
    pub fn next_loss_at(&self, part: u8) -> Option<&'static Effect> {
        let (seen, found) = (std::cell::Cell::new(0u8), std::cell::Cell::new(None));
        self.any_instruction(&|instruction| {
            if let Some(instead) = instruction.next_loss() {
                if seen.get() == part {
                    found.set(Some(instead));
                    return true;
                }
                seen.set(seen.get().saturating_add(1));
            }
            false
        });
        found.get()
    }
}

impl Effect {
    /// What this instruction has happen instead of its controller's next loss of the game, if it says
    /// so ([`crate::NextTime::LoseGame`]).
    pub const fn next_loss(&self) -> Option<&'static Effect> {
        if let Effect::Keyword(crate::KeywordEffect::NextTime(crate::NextTime::LoseGame {
            instead,
        })) = *self
        {
            Some(instead)
        } else {
            None
        }
    }
}

/// Whether carrying out the instruction starts an entry of the store of lasting replacements.
const fn starts_a_lasting_replacement(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::ReplaceUntil { .. }
            | Effect::Keyword(
                crate::KeywordEffect::NextResolveToHand { .. }
                    | crate::KeywordEffect::NextSpell(
                        crate::NextSpellEffect::NextSpellCascade(_)
                            | crate::NextSpellEffect::NextCascadeFor(_)
                    )
            )
    )
}
