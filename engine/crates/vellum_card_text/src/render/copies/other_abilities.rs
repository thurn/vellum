//! Recognising a copy exception that retains every other printed ability of the face
//! ("except it has [this]'s other abilities").

use crate::effect::CopyChange;

use super::super::Ctx;

impl Ctx {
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
}
