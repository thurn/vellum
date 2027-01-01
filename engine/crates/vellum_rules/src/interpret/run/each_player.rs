//! "Each player [does this]": an instruction carried out for several players, whose choices are made in
//! turn order and whose actions happen at once.
//!
//! Implements: none. The parent module declares the rules of carrying out an instruction.

use vellum_card::{Effect, Players};

use super::each_player_may::OfferedSacrifice;
use super::{Run, choices, each_search, instructions};
use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::casting::payment::{self, Given};
use crate::continuous::layers;
use crate::ids::Seat;
use crate::interpret::may;
use crate::interpret::scene::Outcome;
use crate::layout::{Layout, Table};

impl<L: Layout> Run<'_, '_, L> {
    /// Carries out `effect` for each of `players` in turn order (CR 101.4), each of them
    /// "that player" in it. Each begins from what the instruction before this one did, and
    /// the outcome is every player's together, as is who controlled what it moved.
    ///
    /// One action each of them takes is one event
    /// ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "If multiple
    /// players would make choices and/or take actions at the same time, the active player
    /// ... makes any choices required, then the next player in turn order ... Then the
    /// actions happen simultaneously." Its events are kept as one group, though the engine
    /// has each player act in turn. An effect of several steps is carried out whole for each
    /// player, so its events are grouped a step and a player at a time.
    ///
    /// `starting_with_you` is the card's own order, which goes before the rule's (see CR 101.1).
    pub(in crate::interpret) fn for_each_player(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    ) -> Flow {
        if let Effect::Unless {
            effect: consequence,
            player: payer,
            cost,
        } = *effect
            && let Some(given) = Given::of(cost)
            && (matches!(given, Given::Sacrifice(..))
                || self.in_turn_order(players).nth(1).is_some())
        {
            return self.for_each_player_unless(players, consequence, payer, given);
        }
        if let Effect::May {
            player: Players::ThatPlayer,
            effect: offered,
        } = *effect
            && may::asks_plainly(offered)
        {
            return self.for_each_player_may(players, starting_with_you, offered);
        }
        if let Some(offered) = OfferedSacrifice::of(effect)
            && self.in_turn_order(players).nth(1).is_some()
        {
            return self.for_each_player_may_sacrifice(players, starting_with_you, offered);
        }
        if let Some(enters) = each_search::enters(effect)
            && (enters.one_under_you || self.in_turn_order(players).nth(1).is_some())
        {
            return self.search_together(players, starting_with_you, effect, enters);
        }
        let together = self.game.sink.records() && instructions::at_once(effect);
        if together {
            self.game.sink.together();
        }
        let held = self.hold_event(effect);
        let done = self.each_player_in_turn(players, starting_with_you, effect);
        self.release_event(held);
        if together {
            self.game.sink.apart();
        }
        done
    }

    /// Carries out `for_each_player(players, unless(consequence, payer, given))` by collecting
    /// every player's choices in turn order against the same game: what they give, or, giving
    /// nothing, the cards they discard to a `consequence` that is a discard. Then everything
    /// chosen is sacrificed and discarded at once, and any other `consequence` is applied for
    /// each player who gave nothing (CR 101.4).
    #[cold]
    #[inline(never)]
    fn for_each_player_unless(
        &mut self,
        players: Players,
        consequence: &'static Effect,
        payer: Players,
        given: Given,
    ) -> Flow {
        let (before, outer) = (self.registers.outcome, self.registers.that_player);
        layers::refresh(self.game.state, self.game.table, self.game.sink)?;
        let (mut chosen, mut suffered) = (Bitboard::EMPTY, Bitboard::EMPTY);
        let mut unpaid = crate::PlayerSet::NOBODY;
        for player in self.in_turn_order(players) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            let theirs = match self.one(payer) {
                Some(payer) => given.choose(self, consequence, payer, chosen | suffered)?,
                None => None,
            };
            if let Some(theirs) = theirs {
                chosen |= theirs;
            } else if let Some(theirs) =
                payment::choose_consequence(self, consequence, player, chosen | suffered)?
            {
                suffered |= theirs;
            } else {
                unpaid.insert(player);
            }
        }
        let together = self.game.sink.records() && instructions::at_once(consequence);
        if together {
            self.game.sink.together();
        }
        let held = self.hold_event(consequence);
        let done = self.apply_unless(before, chosen, suffered, unpaid, consequence);
        self.release_event(held);
        if together {
            self.game.sink.apart();
        }
        self.registers.that_player = outer;
        done
    }

    /// What [`Run::for_each_player_unless`] does once every choice is made: the outcome is the
    /// consequence's alone, the cards `suffered` and what it did for each player of `unpaid`.
    fn apply_unless(
        &mut self,
        before: Outcome<L>,
        chosen: Bitboard<L::Slot>,
        suffered: Bitboard<L::Slot>,
        unpaid: crate::PlayerSet,
        consequence: &'static Effect,
    ) -> Flow {
        // The cards chosen pay; those suffered are the effect's discards.
        crate::actions::discard::run_as_cost(self, chosen, |run| {
            payment::give_up(run, chosen | suffered)
        })?;
        let mut together = Outcome::acted_on(self.state(), suffered);
        let mut controlled = self.registers.controlled.clone();
        for player in self.game.state.players_in_turn_order(unpaid) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            self.carry_out(consequence)?;
            together = together.with(self.registers.outcome)?;
            let theirs = &self.registers.controlled;
            controlled = Table::from_fn(|player| controlled[player] | theirs[player]);
        }
        self.registers.outcome = together;
        self.registers.controlled = controlled;
        Ok(())
    }

    /// The player who begins the turns of an [`Effect::ForEachPlayer`].
    pub(in crate::interpret) fn first_of(&self, starting_with_you: bool) -> Seat {
        if starting_with_you {
            self.you()
        } else {
            self.state().turn().active()
        }
    }

    pub(super) fn each_player_in_turn(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    ) -> Flow {
        if let Some(condition) = choices::loss_condition(effect) {
            return self.lose_together(players, condition);
        }
        let who = self.scene().players(players);
        self.each_of(self.first_of(starting_with_you), who, effect)
    }

    /// Carries out `effect` for each player of `who` in turn order from `first`.
    #[inline]
    pub(super) fn each_of(
        &mut self,
        first: Seat,
        who: crate::PlayerSet,
        effect: &'static Effect,
    ) -> Flow {
        let (before, outer) = (self.registers.outcome, self.registers.that_player);
        let mut together = Outcome::NOTHING;
        let mut controlled = self.registers.controlled.clone();
        let mut damaged = crate::PlayerSet::NOBODY;
        for player in self.state().players_in_turn_order_from(first, who) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            self.registers.damaged_players = crate::PlayerSet::NOBODY;
            self.carry_out(effect)?;
            damaged = damaged.union(self.registers.damaged_players);
            together = together.with(self.registers.outcome)?;
            let theirs = &self.registers.controlled;
            controlled = Table::from_fn(|player| controlled[player] | theirs[player]);
        }
        self.registers.that_player = outer;
        self.registers.outcome = together;
        self.registers.controlled = controlled;
        self.registers.damaged_players = damaged;
        Ok(())
    }
}
