//! Anchor words ([`Face::anchors`]): a face that asks for one lists two or more, and each of its
//! anchored abilities names one of them. A face that asks each player for one of its words
//! ([`ChosenKind::WordOfEach`]) lists them too, and marks no ability with them.

use super::{Checked, Malformed};
use crate::ability::{Ability, Designation};
use crate::continuous::{ChosenKind, Rewrite};
use crate::definition::Face;

/// How many of `abilities` have the permanent choose an anchor word as it enters, or with `each`,
/// have each player choose a word.
const fn choices(abilities: &[Ability], each: bool) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < abilities.len() {
        if let Some(replacement) = abilities[i].replacement()
            && let Rewrite::Choose(kind, _) = replacement.rewrite
            && (matches!(kind, ChosenKind::WordOfEach) && each
                || matches!(kind, ChosenKind::Anchor) && !each)
        {
            n += 1;
        }
        i += 1;
    }
    n
}

/// Whether each anchored ability of `abilities` names one of `words` words.
const fn named(abilities: &[Ability], words: usize) -> bool {
    let mut i = 0;
    while i < abilities.len() {
        if let Designation::Anchor(word) = abilities[i].designation()
            && word as usize >= words
        {
            return false;
        }
        i += 1;
    }
    true
}

/// The choice, the words and the abilities agree ([`Malformed::Anchors`]). They are linked (see
/// CR 607.2m), so a granted ability, which its grantor's choice says nothing of, has no word.
pub(super) const fn face(face: &Face) -> Checked {
    let words = face.anchors.len();
    let own = choices(face.abilities, false);
    let of_each = choices(face.abilities, true);
    let agrees = if words == 0 {
        own + of_each == 0
    } else {
        words >= 2 && own + of_each == 1
    };
    let marks = if of_each == 0 { words } else { 0 };
    if agrees && named(face.abilities, marks) && named(face.grants, 0) {
        Ok(())
    } else {
        Err(Malformed::Anchors)
    }
}
