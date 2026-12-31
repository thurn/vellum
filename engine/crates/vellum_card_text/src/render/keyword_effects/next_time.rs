//! "The next time ..." and "... next untap step": what happens at a later occasion.

use super::super::Ctx;
use crate::effect::NextTime;
use crate::effect::Objects;
use crate::effect::Players;

impl Ctx {
    /// The clauses of an instruction about the next time something happens.
    pub(super) fn next_time(&mut self, next: NextTime) -> Vec<String> {
        match next {
            NextTime::SkipUntapStep(player) => {
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next untap step", c.possessive(player))
                })]
            }
            // "The next time you would lose the game this turn, instead draw seven cards".
            NextTime::LoseGame { instead } => {
                let mut clauses = self.effect(instead);
                let first = "the next time you would lose the game this turn, instead ";
                crate::render::clauses::prefix(&mut clauses, first);
                clauses
            }
            NextTime::SkipDrawStep(player) => {
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next draw step", c.possessive(player))
                })]
            }
            NextTime::SkipPhase(player, phase) => {
                let phase = phase_name(phase);
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next {phase}", c.possessive(player))
                })]
            }
            NextTime::SkipPhaseThisTurn(player, phase) => {
                let phase = phase_name(phase);
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next {phase} this turn", c.possessive(player))
                })]
            }
            NextTime::SkipTurn(player) => {
                vec![self.clause(player, ("skip", "skips"), |c| {
                    format!("{} next turn", c.possessive(player))
                })]
            }
            NextTime::KeepTapped(player, types) => {
                vec![self.keeps_tapped(player, types)]
            }
            NextTime::KeepAllTapped(player, types) => {
                vec![self.keeps_all_tapped(player, types)]
            }
            NextTime::TapAndSkipUntapOf { objects, player } => {
                let tap = self.tap(objects);
                let whose = self.player(player);
                let possessive = if player == Players::You {
                    "your".to_owned()
                } else if whose.starts_with("target ") {
                    "that player's".to_owned()
                } else {
                    format!("{whose}'s")
                };
                vec![
                    tap,
                    format!("those creatures don't untap during {possessive} next untap step"),
                ]
            }
            NextTime::SkipUntapOf { objects, player } => {
                let plural = self.is_plural(objects);
                let verb = if plural { "don't" } else { "doesn't" };
                let subject = if objects == Objects::This {
                    "it".to_owned()
                } else {
                    self.objects(objects)
                };
                let whose = self.player(player);
                let possessive = if player == Players::You {
                    "your".to_owned()
                } else if whose.starts_with("target ") {
                    "that player's".to_owned()
                } else {
                    format!("{whose}'s")
                };
                vec![format!(
                    "{subject} {verb} untap during {possessive} next untap step"
                )]
            }
            NextTime::SkipUntaps { objects, steps } => {
                let clause = self.skip_next_untap(objects);
                let steps = crate::render::words::number(steps);
                vec![clause.replace("next untap step", &format!("next {steps} untap steps"))]
            }
            NextTime::ReturnAsYouUntap(objects) => {
                vec![self.returns_as_you_untap(objects)]
            }
            NextTime::SurviveDestruction(objects) => {
                let what = self.objects(objects);
                vec![format!(
                    "the next time {what} would be destroyed this turn, remove all damage marked on \
                     it instead"
                )]
            }
            NextTime::AdaptAsBare(objects) => {
                let what = self.objects(objects);
                vec![format!(
                    "the next time {what} adapts this turn, it adapts as though it had no +1/+1 \
                     counters on it"
                )]
            }
        }
    }
}

/// The words for a phase that a player skips.
fn phase_name(phase: vellum_card::TurnPhase) -> &'static str {
    match phase {
        vellum_card::TurnPhase::Beginning => "beginning phase",
        vellum_card::TurnPhase::Main => "main phase",
        vellum_card::TurnPhase::Combat => "combat phase",
        vellum_card::TurnPhase::Ending => "ending phase",
    }
}
