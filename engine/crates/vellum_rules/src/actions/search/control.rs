//! Controlling a player while they search their library and exiling what they find with
//! permission to play it using mana of any color
//! ([`vellum_card::Governed::ControlSearchAndExileFound`]).
//!
//! Implements: none. Applies the enclosing search module's rules and kernel control.

use vellum_card::CastTerms;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::{Duration, Zone};
use crate::zones;

/// Whether this search changed `Turn::scoped_control`.
enum PriorControl {
    /// Turn control was newer, so scoped control was left alone.
    Unchanged,
    /// Scoped control was started; restore this value when the search ends.
    Restore(Option<(Seat, Seat)>),
}

/// Active scoped control during a library search. Holds the applicable
/// [`vellum_card::Governed::ControlSearchAndExileFound`] permanents (ordered by ascending
/// timestamp) and whether scoped control must be restored when the search finishes.
pub(super) struct SearchControl<L: Layout> {
    makers: Vec<(L::Slot, Seat)>,
    prior: PriorControl,
}

impl<L: Layout> SearchControl<L> {
    /// Checks for active search-controlling effects on `searcher` searching `owner`'s library and,
    /// if any apply, redirects `searcher`'s decisions and knowledge to the controller of the most
    /// recently entered one unless an active turn-controlling effect on `searcher` has a newer
    /// timestamp (see [CR 724.1a], see [CR 724.4], see [CR 724.5]). The exile-and-play replacement
    /// applies either way. Zero allocations and one bit test when no card in the game has such a
    /// rule.
    ///
    /// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
    /// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    #[inline]
    pub(super) fn begin(
        game: &mut Game<'_, L>,
        searcher: Seat,
        owner: Seat,
    ) -> Result<Option<Self>, Stop> {
        let makers = crate::continuous::rule_change::search_controllers(game, searcher, owner)?;
        let Some(&(newest_maker, controller)) = makers.last() else {
            return Ok(None);
        };
        let agent_ts = game.state.object(newest_maker).timestamp();
        let turn_is_newer = game
            .state
            .turn_control_timestamp(searcher)
            .is_some_and(|turn_ts| turn_ts > agent_ts);
        let prior = if turn_is_newer {
            PriorControl::Unchanged
        } else {
            PriorControl::Restore(game.state.begin_scoped_control(searcher, controller))
        };
        Ok(Some(Self { makers, prior }))
    }

    /// Restores the prior search control when a search aborts with a non-pause error (e.g.
    /// [`Stop::Full`]), so scoped control never leaks out of the search.
    #[cold]
    #[inline(never)]
    pub(super) fn abort(self, game: &mut Game<'_, L>) {
        if let PriorControl::Restore(prev) = self.prior {
            game.state.end_scoped_control(prev);
        }
    }

    /// Finishes the controlled search: if any cards were found, exiles them instead of letting the
    /// search instruction move them, grants the chosen effect's controller indefinite permission to
    /// play each exiled card by its new exile identity (see [CR 400.7]) with flexible color, and
    /// restores the prior search control.
    ///
    /// When multiple players control applicable effects, `searcher` (under the active search
    /// controller's control, see [CR 724.5]) chooses which replacement effect applies.
    ///
    /// Returns `true` when the found cards were exiled by this effect (so the caller skips moving
    /// them to the search's printed destination).
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    #[cold]
    #[inline(never)]
    pub(super) fn finish_and_exile(
        self,
        game: &mut Game<'_, L>,
        resolution: &mut Resolution<'_, L>,
        searcher: Seat,
        cards: Bitboard<L::Slot>,
    ) -> Result<bool, Stop> {
        if cards.is_empty() {
            if let PriorControl::Restore(prev) = self.prior {
                game.state.end_scoped_control(prev);
            }
            return Ok(false);
        }
        let (winner_maker, winner_controller) = self.choose_exiler(game, resolution, searcher)?;
        let source = game.state.card_really_is(winner_maker);
        zones::move_all_by(game, searcher, cards, Zone::Exile, Reason::Effect)?;
        let terms = CastTerms::PLAIN.played().any_color();
        for &slot in game.state.in_game_order(game.table, cards)?.iter() {
            if game.state.object(slot).zone() == Zone::Exile {
                let exiled = game.state.object_ref(slot);
                crate::casting::permit::grant_from_source(
                    game,
                    source,
                    exiled,
                    winner_controller,
                    Duration::Indefinite,
                    terms,
                )?;
            }
        }
        if let PriorControl::Restore(prev) = self.prior {
            game.state.end_scoped_control(prev);
        }
        Ok(true)
    }

    /// Picks which applicable permanent's exile-and-play replacement applies. When all applicable
    /// permanents share a controller, no choice is needed; otherwise `searcher` (currently
    /// controlled by the latest-timestamp effect's controller) chooses among them.
    fn choose_exiler(
        &self,
        game: &mut Game<'_, L>,
        resolution: &mut Resolution<'_, L>,
        searcher: Seat,
    ) -> Result<(L::Slot, Seat), Stop> {
        let last = *self.makers.last().expect("at least one maker");
        let distinct_controllers = self.makers.iter().any(|&(_, c)| c != last.1);
        if !distinct_controllers {
            return Ok(last);
        }
        let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
        // Offer in descending timestamp order so the active search controller's most recent
        // permanent is first.
        for &(maker, _) in self.makers.iter().rev() {
            options.push(Opt::Object(maker))?;
        }
        let d = Decision::options(
            searcher,
            DecisionKind::ChooseObject,
            options,
            Prompt::new(Purpose::Replace),
        );
        let choice = resolution.answer(game, &d)?;
        Ok(choice
            .as_index()
            .and_then(|i| self.makers.iter().rev().nth(i).copied())
            .unwrap_or(last))
    }
}
