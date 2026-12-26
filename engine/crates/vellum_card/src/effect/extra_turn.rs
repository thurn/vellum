//! [`ExtraTurn`]: an extra turn during which a rule of the game is changed.

use super::Players;
use crate::AbilityIx;
use crate::continuous::RuleChange;

/// "[Player] takes an extra turn after this one. During that turn, [rule change]."
/// ([`crate::KeywordEffect::ExtraTurn`]).
///
/// The rule changes as that very turn begins and until it ends, however many other turns come
/// first, and never if the turn is skipped ([CR 614.10a]): "Anything scheduled for a skipped
/// step, phase, or turn won’t happen."
///
/// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
#[derive(Clone, Copy, Debug)]
pub struct ExtraTurn {
    /// Who takes the turn.
    pub player: Players,
    /// What changes during it, for every player: "damage can't be prevented".
    pub rule: &'static RuleChange,
    /// The ability of this face that triggers in that turn, if there is one: "At the beginning
    /// of that turn's end step, you lose the game."
    pub delayed: Option<AbilityIx>,
}

impl ExtraTurn {
    /// Whether the engine can carry it out: only a rule change that is every player's begins with
    /// a turn.
    pub(crate) const fn is_sayable(&self) -> bool {
        matches!(self.rule.players, Players::EachPlayer)
    }
}
