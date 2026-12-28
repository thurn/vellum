//! Which steps and phases a rule change may have players skip.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, Players, RuleChange, TurnPhase, TurnStep};

use super::{RuleKind, Unchecked};

/// The kind of "[players] skip [step]" or "skip each instance of [phase]": of the steps of the
/// beginning phase, and of main phases and combats. A resolving effect may say it of a target
/// player and of the player an event named too.
pub(super) fn of_skip(rule: &RuleChange, supported_players: bool) -> Result<RuleKind, Unchecked> {
    if !matches!(
        rule.what,
        Governed::TakeStep(TurnStep::Untap | TurnStep::Upkeep | TurnStep::Draw)
            | Governed::TakePhase(TurnPhase::Main | TurnPhase::Combat)
    ) {
        Err(Unchecked::Rule)
    } else if supported_players || matches!(rule.players, Players::ThatPlayer | Players::Target(_))
    {
        Ok(RuleKind::SkipStep)
    } else {
        Err(Unchecked::Players)
    }
}
