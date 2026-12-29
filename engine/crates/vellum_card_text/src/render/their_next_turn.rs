//! A delayed triggered ability about a player that lasts until the end of that player's next turn.

use super::Ctx;
use crate::continuous::Duration;
use crate::effect::Players;
use crate::index::AbilityIx;

impl Ctx {
    /// "Until the end of defending player's next turn, that player gets two rad counters whenever
    /// they cast a spell": the duration names the player, and the event comes last. Nothing of an
    /// ability with another duration, or of one without an event to word last.
    pub(super) fn grant_until_their_next_turn(
        &mut self,
        ability: AbilityIx,
        player: Players,
    ) -> Option<Vec<String>> {
        let granted = self.face?.abilities.get(ability.index())?;
        if granted.trigger()?.until != Some(Duration::EndOfTheirNextTurn) {
            return None;
        }
        let whose = self.possessive(player);
        let mut clauses = self.delayed(granted);
        let first = clauses.first_mut()?;
        let (event, effect) = first.split_once(", ")?;
        let event = event.replacen("whenever that player casts ", "whenever they cast ", 1);
        *first = format!("until the end of {whose} next turn, {effect} {event}");
        Some(clauses)
    }
}
