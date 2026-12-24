//! Anchor words ([`Face::anchors`]): a face that asks for one lists two or more, and each of its
//! anchored abilities names one of them.

use super::{Checked, Malformed};
use crate::ability::{Ability, Designation};
use crate::continuous::{ChosenKind, Rewrite};
use crate::definition::Face;

/// How many of `abilities` have the permanent choose an anchor word as it enters.
const fn choices(abilities: &[Ability]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < abilities.len() {
        if let Some(replacement) = abilities[i].replacement()
            && matches!(replacement.rewrite, Rewrite::Choose(ChosenKind::Anchor, _))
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
    let asks = choices(face.abilities);
    let agrees = if words == 0 {
        asks == 0
    } else {
        words >= 2 && asks == 1
    };
    if agrees && named(face.abilities, words) && named(face.grants, 0) {
        Ok(())
    } else {
        Err(Malformed::Anchors)
    }
}
