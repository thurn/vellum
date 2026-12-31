//! Where in a turn something may happen: the point of a [`Condition::During`].

use crate::effect::{Condition, Players};
use crate::{TurnPhase, TurnStep};

/// A point in a turn ([CR 500.1]): "A turn consists of five phases, in this order: beginning,
/// precombat main, combat, postcombat main, and ending. ... The beginning, combat, and ending
/// phases are further broken down into steps, which proceed in order."
///
/// [CR 500.1]: https://yawgatog.com/resources/magic-rules/#R5001
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurnPoint {
    /// Augur il-Vec requires your upkeep. Defiant Stand requires the declare attackers step.
    Step(TurnStep),
    /// "During combat", "during your main phase": the current step is one of this phase's.
    /// [`TurnPhase::Main`] is either main phase. Savage Beating requires combat on your turn.
    Phase(TurnPhase),
    /// "Before attackers are declared", "before blockers are declared": the first such step of
    /// the turn has not begun. With several combat phases, Alaborn Veteran's ability can be
    /// activated only before the declare attackers step of the first one (its 2013-09-20
    /// ruling).
    BeforeStep(TurnStep),
    /// "During combat before blockers are declared": the current step is of the same phase as this
    /// one and comes before it. A turn with several combat phases has such a time in each of them,
    /// which [`TurnPoint::BeforeStep`] has only in the first. Melee (its 2013-09-20 ruling).
    InPhaseBefore(TurnStep),
    /// "After their upkeep step": the first such step of the turn has already ended. Reset uses it
    /// ("Cast this spell only during an opponent's turn after their upkeep step.").
    AfterStep(TurnStep),
    /// "During combat after blockers are declared": the declare blockers step of the current combat
    /// phase has begun. A turn with several combat phases has such a time in each of them (Chaotic
    /// Strike's 2013-09-20 ruling), and a combat without attackers has none, because its declare
    /// blockers step is skipped ([CR 508.8]): "If no creatures are declared as attackers or put
    /// onto the battlefield attacking, skip the declare blockers and combat damage steps."
    ///
    /// [CR 508.8]: https://yawgatog.com/resources/magic-rules/#R5088
    AfterBlockersDeclared,
}

/// "During your upkeep", "during combat", "during your turn, before attackers are declared":
/// [`Condition::During`]. Augur il-Vec ("Activate only during your upkeep."), Alaborn Veteran
/// and Defiant Stand use it.
pub const fn during(turn: Option<Players>, point: TurnPoint) -> Condition {
    Condition::During { turn, point }
}
