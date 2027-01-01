//! How long a player controls another ([`crate::TurnEffect::ControlPlayer`]).

/// When "you control [player]" applies. It waits for the turn or phase it names, and one that is
/// skipped does not use it up (see [CR 724.1b]): "If a turn is skipped, any pending
/// player-controlling effects wait until the player who would be affected actually takes a turn."
///
/// [CR 724.1b]: https://yawgatog.com/resources/magic-rules/#R7241b
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlSpan {
    /// "During that player's next turn", as Mindslaver says.
    NextTurn,
    /// Control the next turn this player actually takes and give them an extra turn immediately
    /// after that turn: "You gain control of target opponent during that player's next turn.
    /// After that turn, that player takes an extra turn." Nobody controls the extra turn, and
    /// the player takes it even when a control created later overwrites this one.
    NextTurnThenExtra,
    /// "During their next combat phase", as Secret of Bloodbending says: a limited duration, as
    /// [CR 724.2] calls it, which ends as that phase does.
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    NextCombatPhase,
    /// "While they're searching their libraries", as Opposition Agent says: a limited duration
    /// ([CR 724.2]) scoped to the search continuation.
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    WhileSearching,
    /// "Until Word of Command finishes resolving": from this instruction until the spell or ability
    /// it is part of has finished resolving, whoever's turn it is: a limited duration ([CR 724.2]).
    /// The outcome of the instruction before stays what [`crate::Objects::Those`] names, so "the
    /// player plays that card" can follow it.
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    ThisResolution,
    /// "If the chosen card is cast as a spell, you control the player while that spell is
    /// resolving": while the spell that the instruction before cast resolves, and never if it leaves
    /// the stack without resolving. Nothing if that instruction cast no spell, as when a land was
    /// played. A limited duration too ([CR 724.2]).
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    ThatSpellResolving,
}

impl ControlSpan {
    /// Whether the control is of a whole turn, not of one phase or search.
    pub const fn is_turn(self) -> bool {
        match self {
            ControlSpan::NextTurn | ControlSpan::NextTurnThenExtra => true,
            ControlSpan::NextCombatPhase
            | ControlSpan::WhileSearching
            | ControlSpan::ThisResolution
            | ControlSpan::ThatSpellResolving => false,
        }
    }
}
