//! "Spells that can target only Walls" and "abilities that can target only Walls": a question
//! about the printed target words of a spell or ability, not about what is on the battlefield.

use super::{TargetKind, TargetSpec};
use crate::ability::Ability;
use crate::filter::Filter;

impl Filter {
    /// Whether everything this accepts is something `what` accepts, as far as its structure
    /// says: it is `what`, one of the parts it asks all of demands it, or every one of its
    /// alternatives does. So "blocking Wall" demands "Wall", and "Wall or creature" doesn't.
    pub fn demands(&self, what: &Filter) -> bool {
        if self == what {
            return true;
        }
        if let Filter::All(parts) = self {
            parts.iter().any(|part| part.demands(what))
        } else if let Filter::AnyOf(parts) = self {
            !parts.is_empty() && parts.iter().all(|part| part.demands(what))
        } else {
            false
        }
    }
}

impl TargetSpec {
    /// Whether this target word can choose only permanents that `what` accepts. A word that can
    /// name a player, a spell, an ability or a card in another zone can choose something else
    /// ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)).
    pub fn can_target_only(&self, what: &Filter) -> bool {
        matches!(self.kind, TargetKind::Permanent) && self.filter.demands(what)
    }
}

impl Ability {
    /// Whether every target word of this ability, in every mode, can choose only permanents that
    /// `what` accepts. `None` for an ability with no target word.
    pub fn can_target_only(&self, what: &Filter) -> Option<bool> {
        let only = |specs: &[TargetSpec]| specs.iter().all(|spec| spec.can_target_only(what));
        match self.targets_or_modes() {
            Ok(specs) => (!specs.is_empty()).then(|| only(specs)),
            Err(modal) => (modal.modes.iter().any(|mode| !mode.targets.is_empty()))
                .then(|| modal.modes.iter().all(|mode| only(mode.targets))),
        }
    }
}
