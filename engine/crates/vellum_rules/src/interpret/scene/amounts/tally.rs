//! Turn tallies ([`vellum_card::Amount::Tally`]): how much of something happened this turn,
//! last turn or this game for each of the players an amount names, summed. Silversmote
//! Ghoul's "you gained 3 or more life this turn", Afflicted Deserter's "no spells were cast
//! last turn" and Enterprising Scallywag's "you descended this turn" (see [CR 700.11]): "'The
//! number of times [a player] descended this turn' means 'the number of permanent cards put
//! into [that player's] graveyard from anywhere this turn.'" Each count is kept where a card
//! of the game reads it (`vellum_kernel`'s `Tallies`).
//!
//! [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011

use vellum_card::{Comparison, Players, Span, Tally};

use crate::layout::Layout;

use super::super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// `tally` of `span`, summed over the players `players` names. A tally kept as yes or no
    /// counts 1 for each player it happened to.
    pub(in crate::interpret::scene) fn tally(
        &self,
        players: Players,
        tally: Tally,
        span: Span,
    ) -> i64 {
        let named = self.players(players);
        (self.s.with_departed_actors(players, named).in_seat_order())
            .map(|player| self.s.tallied(self.t, tally, span, player))
            .fold(0, i64::saturating_add)
    }

    /// Whether `left` compared with `right` asks only whether a tally happened
    /// ([`Tally::reads_flag`]), and if so the answer: "if you gained life this turn" reads
    /// whether any of the players gained life, from the flag the game keeps for it.
    pub(in crate::interpret::scene) fn tally_flag_test(
        &self,
        left: vellum_card::Amount,
        comparison: Comparison,
        right: vellum_card::Amount,
    ) -> Option<bool> {
        let (vellum_card::Amount::Tally(players, tally, span), vellum_card::Amount::Fixed(n)) =
            (left, right)
        else {
            return None;
        };
        let happened = tally.reads_flag(span, comparison, i64::from(n))?;
        let named = self.players(players);
        let any = (self.s.with_departed_actors(players, named).in_seat_order())
            .any(|player| self.s.tally_happened(self.t, tally, span, player));
        Some(any == happened)
    }
}
