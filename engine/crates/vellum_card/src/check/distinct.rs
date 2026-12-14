//! "Another target" among an ability's targets ([`TargetSpec::distinct`]) and "another target"
//! of a permanent's ability ([`TargetSpec::other`]): where each may be said.

use super::{Checked, Malformed};
use crate::ability::{Ability, AbilityKind};
use crate::target::TargetSpec;

/// The most specs one ability or mode may link by distinctness, so that the rules check
/// whether they can all be filled over at most sixteen subsets of them.
pub const MOST_LINKED: usize = 4;

/// Whether the target specs of `ability`, or of each of its modes, say "another target" only
/// where it can mean something: never `distinct` on the first spec, never more than
/// [`MOST_LINKED`] specs linked by it, and never `other` on a spell, which has no source to
/// exclude.
pub(super) const fn ability(ability: &Ability) -> Checked {
    let spell = matches!(ability.kind(), AbilityKind::Spell);
    if let Some(modal) = ability.modes() {
        let mut i = 0;
        while i < modal.modes.len() {
            if let Err(malformed) = specs(modal.modes[i].targets, spell) {
                return Err(malformed);
            }
            i += 1;
        }
        return Ok(());
    }
    specs(ability.targets(), spell)
}

/// [`ability`] for one list of specs: an ability's own, or one mode's.
const fn specs(targets: &[TargetSpec], spell: bool) -> Checked {
    let mut i = 0;
    while i < targets.len() {
        if spell && targets[i].other {
            return Err(Malformed::OtherOnSpell);
        }
        if targets[i].distinct {
            if i == 0 {
                return Err(Malformed::DistinctFirst);
            }
            if i >= MOST_LINKED {
                return Err(Malformed::TooManyDistinct);
            }
        }
        i += 1;
    }
    Ok(())
}
