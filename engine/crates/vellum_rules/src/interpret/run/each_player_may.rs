//! "Each player may [do several things]" ([`Effect::ForEachPlayer`] of an [`Effect::May`]): who
//! will is settled first, and then those who will do each thing together.
//!
//! Implements: none. Asks and acts in the order the parent module declares (CR 101.4).

use vellum_card::{Effect, Players};
use vellum_kernel::reference::Hand;

use crate::PlayerSet;
use crate::card::{Flow, Stop};
use crate::continuous::rule_change::cant_cause_discard;
use crate::ids::Seat;
use crate::interpret::scene::Outcome;
use crate::interpret::{Run, may};
use crate::layout::{Layout, Table};

use super::instructions;

impl<L: Layout> Run<'_, '_, L> {
    /// "Each player may [effect]", where the effect is several instructions: every player says in
    /// turn order whether they will, against the same game, and then it is done for those who said
    /// so (see [CR 101.4]): "First, the active player ... makes any choices required, then the next
    /// player in turn order ... makes any choices required, followed by the remaining nonactive
    /// players in turn order. Then the actions happen simultaneously." So nobody who has yet to
    /// answer sees the cards that an earlier player exiled, and nobody draws while another still
    /// holds the hand they are discarding ([`Run::each_step_together`]).
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    #[cold]
    #[inline(never)]
    pub(super) fn for_each_player_may(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    ) -> Flow {
        let first = self.first_of(starting_with_you);
        let who = self.scene().players(players);
        let mut agreed = PlayerSet::NOBODY;
        for player in self.state().players_in_turn_order_from(first, who) {
            if !self.cant_discard_for(player, effect) && may::agrees(self, player)? {
                agreed.insert(player);
            }
        }
        if let Effect::Sequence(steps) = *effect
            && steps.iter().all(moves_cards)
        {
            crate::coverage::hit(effect);
            return self.each_step_together(first, agreed, steps);
        }
        let held = self.hold_event(effect);
        let done = self.each_of(first, agreed, effect);
        self.release_event(held);
        done
    }

    /// Whether `effect` has `player` discard while a rule keeps this spell or ability from causing
    /// them to, as Tamiyo, Collector of Tales does. They then can't agree to it (see [CR 608.2d]):
    /// "The player can't choose an option that's illegal or impossible". One with no cards in hand
    /// has nothing to discard, and may agree.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    fn cant_discard_for(&self, player: Seat, effect: &Effect) -> bool {
        let discards = matches!(effect, Effect::Sequence(steps) if steps.iter().any(|step| {
            matches!(step, Effect::Discard { .. } | Effect::DiscardCards(_))
        }));
        discards
            && !self.state().cards_in(player, Hand).slots().is_empty()
            && cant_cause_discard(self.state(), self.game.table, player, self.you())
    }

    /// Carries out each of `steps` for every player of `who`, in turn order from `first`, before
    /// the next step: all of them discard their hands, and then all of them draw. In each step a
    /// player begins from what the step before it did for them, as "those cards" they exiled. The
    /// outcome is what the last step did for them all.
    fn each_step_together(
        &mut self,
        first: Seat,
        who: PlayerSet,
        steps: &'static [Effect],
    ) -> Flow {
        let outer = self.registers.that_player;
        let mut theirs = [self.registers.outcome; Seat::MAX];
        let mut last = Outcome::NOTHING;
        for step in steps {
            let together = self.game.sink.records() && instructions::at_once(step);
            if together {
                self.game.sink.together();
            }
            let held = self.hold_event(step);
            let done = self.step_for_each(first, who, step, &mut theirs);
            self.release_event(held);
            if together {
                self.game.sink.apart();
            }
            last = done?;
        }
        self.registers.that_player = outer;
        self.registers.outcome = last;
        Ok(())
    }

    /// One step of [`Run::each_step_together`]: what it did for all the players of `who`.
    fn step_for_each(
        &mut self,
        first: Seat,
        who: PlayerSet,
        step: &'static Effect,
        theirs: &mut [Outcome<L>; Seat::MAX],
    ) -> Result<Outcome<L>, Stop> {
        let mut all = Outcome::NOTHING;
        let mut controlled = self.registers.controlled.clone();
        for player in self.state().players_in_turn_order_from(first, who) {
            self.registers.that_player = Some(player);
            self.registers.outcome = theirs[player.index()];
            self.carry_out(step)?;
            theirs[player.index()] = self.registers.outcome;
            all = all.with(self.registers.outcome)?;
            let moved = &self.registers.controlled;
            controlled = Table::from_fn(|player| controlled[player] | moved[player]);
        }
        self.registers.controlled = controlled;
        Ok(all)
    }
}

/// Whether `step` exiles, discards or shuffles away cards, draws, or permits a play of the cards
/// moved, under a condition or not. Such a step hands the next one nothing but its outcome, which
/// [`Run::each_step_together`] keeps for each player.
fn moves_cards(step: &Effect) -> bool {
    if let Effect::If {
        then, otherwise, ..
    } = *step
    {
        return moves_cards(then) && otherwise.is_none_or(moves_cards);
    }
    matches!(
        step,
        Effect::Exile(_)
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::ShuffleInto { .. }
            | Effect::Draw { .. }
            | Effect::PermitCast { .. }
    )
}
