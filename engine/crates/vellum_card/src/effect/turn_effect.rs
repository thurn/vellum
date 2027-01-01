//! [`TurnEffect`]: instructions about turns and the game as a whole: controlling a player, extra turns, steps and
//! phases, and ending, restarting, winning or losing the game. Reached through
//! [`crate::Effect::Turn`].

use crate::{AbilityIx, Amount, Filter, Players, TurnPhase};

/// An instruction about turns or the whole game.
#[derive(Clone, Copy, Debug)]
pub enum TurnEffect {
    /// "[Player] wins the game" (see CR 104.2b).
    WinGame(Players),
    /// "The game is a draw" (see CR 104.4c), whoever can't win or lose. Celestial Convergence.
    DrawGame,
    /// "[Player] loses the game" (see CR 104.3e).
    LoseGame(Players),
    /// "You control [player] during [span]" (see CR 724.1).
    ControlPlayer(Players, super::ControlSpan),
    /// "[Controller] controls [player] during [span]" (see CR 724.1): [`TurnEffect::ControlPlayer`]
    /// by someone other than the effect's controller. Nothing where either names nobody, as when
    /// a target is illegal. Cruel Entertainment.
    ControlPlayerBy {
        controller: Players,
        player: Players,
        span: super::ControlSpan,
    },
    /// "[Player] takes an extra turn after this one" (CR 500.7), and any ability of that turn.
    ExtraTurn(Players, Option<AbilityIx>),
    /// "That player gets an additional [step] after this step", in this phase (see CR 500.9).
    AdditionalStep(crate::TurnStep),
    /// "You get [amount] additional [step]s after this phase" (`build::additional_step_phases`).
    AdditionalStepPhases(crate::TurnStep, &'static Amount),
    /// Adds these phases after a current one matching `after` (CR 500.8); `only` limits attackers.
    AdditionalPhases {
        after: TurnPhase,
        phases: &'static [TurnPhase],
        only: Option<&'static crate::RuleChange>,
    },
    /// "After the second main phase this turn, there's [phases]", unless it has ended (CR 505.1a).
    PhasesAfterSecondMain(&'static [TurnPhase]),
    /// "End the turn" ([CR 725.1](https://yawgatog.com/resources/magic-rules/#R7251)): stop
    /// resolving, exile the stack and go to cleanup. The skipped steps trigger nothing. An ability
    /// waiting for the next end step waits for the next one that begins. Triggers from ending the
    /// turn go on the stack in cleanup, where priority is followed by another cleanup step.
    EndTurn,
    /// "Reverse the game's turn order" (`build::reverse_turn_order`).
    ReverseTurnOrder,
    /// Restarts the game with the linked cards that pass the filter kept (CR 728.4, CR 728.5).
    RestartGame { filter: Filter },
}
