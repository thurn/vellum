//! Recognising a copy exception that retains every other printed ability of the face
//! ("except it has [this]'s other abilities").

use crate::effect::{CopyChange, Objects};
use crate::filter::Filter;

use super::super::Ctx;
use super::super::filters::Kind;

impl Ctx {
    /// "For each artifact and creature they controlled, create a token that's a copy of it" on a
    /// delayed [`crate::TriggerEvent::PlayerLoses`] trigger carrying those permanents.
    pub(super) fn carried_of_losing_player(
        &mut self,
        of: Objects,
    ) -> Option<(String, &'static str)> {
        if of != Objects::Carried {
            return None;
        }
        let trigger = self.trigger?;
        if trigger.event != crate::TriggerEvent::PlayerLoses {
            return None;
        }
        let crate::Subject::A(filter) = trigger.subject else {
            return None;
        };
        if matches!(filter, Filter::Any) {
            return None;
        }
        let each = if let Filter::AnyOf(parts) = filter {
            let nouns: Vec<String> = parts
                .iter()
                .map(|part| self.noun(*part, Kind::Permanent).singular(Kind::Permanent))
                .collect();
            format!(
                "{} they controlled",
                super::super::words::list(&nouns, "and")
            )
        } else {
            let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            format!("{noun} they controlled")
        };
        Some((each, "it"))
    }

    /// Whether `changes` is a list of [`CopyChange::Has`] entries that matches every printed
    /// ability of the current face other than the ability being rendered.
    pub(super) fn has_other_abilities(&self, changes: &[CopyChange]) -> bool {
        let (Some(face), Some(this)) = (self.face, self.ability) else {
            return false;
        };
        if changes.is_empty() {
            return false;
        }
        let this_debug = format!("{this:?}");
        let mut skipped_this = false;
        let others: Vec<String> = face
            .abilities
            .iter()
            .filter_map(|ability| {
                let debug = format!("{ability:?}");
                if !skipped_this && debug == this_debug {
                    skipped_this = true;
                    return None;
                }
                Some(debug)
            })
            .collect();
        if !skipped_this || others.len() != changes.len() {
            return false;
        }
        changes.iter().zip(others).all(|(change, other)| {
            let CopyChange::Has(ix) = *change else {
                return false;
            };
            face.grants
                .get(ix.index())
                .is_some_and(|grant| format!("{grant:?}") == other)
        })
    }

    /// The changes of a "becomes a copy" exception, one clause each, except that "it has this
    /// ability and \"...\"" says "it has" once for both abilities.
    pub(in crate::render) fn exception_clauses(
        &mut self,
        changes: &[CopyChange],
        plural: bool,
    ) -> Vec<String> {
        match *changes {
            [first @ CopyChange::Has(this), CopyChange::Has(other)]
                if self.is_this_ability(this) && !self.is_this_ability(other) =>
            {
                vec![self.copy_change(first, plural), self.granted(other)]
            }
            _ => (changes.iter())
                .map(|&change| self.copy_change(change, plural))
                .collect(),
        }
    }
}
