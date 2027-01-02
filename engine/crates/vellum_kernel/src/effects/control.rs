//! Player-controlling effects in the Effects store (see [CR 724.1]): "Some cards allow a player to
//! control another player during that player's next turn." An entry
//! ([`super::Payload::Control`], the controller's seat) is on the controlled player and waits
//! for that player's next turn: [`State::begin_turn`] takes the one created last
//! ([CR 724.1a]), ends every one on that player, and makes its controller the turn's
//! ([`crate::state::Turn::controller`]), which the next turn's beginning clears. The
//! controller then answers that player's decisions ([`State::decider`]) and learns what they
//! learn, from the turn's start on, and keeps it (see [CR 724.4]; `State::sharer`).
//!
//! An entry may wait for the player's next combat phase instead ([`ControlSpan`]).
//! [`State::begin_step`] applies it as that phase begins, and the entry then stays, naming who
//! decides for the player once the phase ends ([`Controlling::UntilCombatEnds`]):
//! [`State::end_combat`] takes it.
//!
//! An entry may also give the player an extra turn after the controlled one
//! ([`ControlSpan::NextTurnThenExtra`]). That turn is added when the controlled turn begins,
//! because it comes "directly after the specified turn" (see [CR 500.7]), whichever turn that
//! turns out to be. Until then the entry holds it, and it is not among the extra turns that
//! wait to follow the current turn ([`super::extra_turn`]).
//!
//! An entry may be on a spell instead, and applies while that spell resolves
//! ([`State::begin_control_of_resolution`]). It ends with the spell, whether the spell resolves or
//! not. That control, one of the rest of a resolution and one of a search are kept in
//! `Turn::scoped_control`, since each begins and ends within one resolution.
//!
//! [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
//! [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
//! [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
//! [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
//!
//! Implements: CR 724.1a, CR 724.2, CR 724.9

use crate::effects::one_time::OneTime;
use crate::fixed::Full;
use vellum_card::ControlSpan;

use super::{Affects, ContinuousEffect, Effects, Kinds, LayerChange, Payload};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::object::ObjectRef;
use crate::state::State;
use crate::table::GameTable;

/// When a player-controlling effect applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Controlling {
    /// It waits for the affected player's next turn or combat phase.
    Waiting(ControlSpan),
    /// A control of this turn is under way. Its timestamp stays in the store so that a
    /// search-controlling effect can compare timestamps ([CR 724.1a]), and [`State::begin_turn`]
    /// ends it as the next turn begins.
    ///
    /// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
    UntilTurnEnds,
    /// A control of this combat phase alone is under way. As the phase ends, the entry's player
    /// decides for the affected player again: the player who controls their whole turn, or
    /// they themselves.
    UntilCombatEnds,
    /// Nobody controls the affected player through this entry, because the player who would have
    /// has left the game. The extra turn after the affected player's next turn
    /// ([`ControlSpan::NextTurnThenExtra`]) still waits for that turn. The entry's player is
    /// the affected player.
    ExtraTurnOnly,
    /// The entry is on a spell. While that spell resolves, the entry's player controls this one
    /// ([`vellum_card::ControlSpan::ThatSpellResolving`]).
    AsItResolves(Seat),
}

/// Whether `e` holds an extra turn after `player`'s next turn and no control.
/// How [`State::waiting_control_words`] begins. A save written before checkpoints said it holds
/// nothing there, and a replay accepts that.
pub const WAITING_CONTROL_WORDS: &str = "a waiting control of player";

fn holds_only_turn_of<L: Layout>(e: &ContinuousEffect<L>, player: Seat) -> bool {
    matches!(e.payload, Payload::Control(_, Controlling::ExtraTurnOnly))
        && matches!(e.affected, Affects::Player(p) if p == player)
}

impl<L: Layout> Effects<L> {
    /// Ends any active turn-control entry from the previous turn and every player-controlling
    /// effect waiting for `player`'s turn, which begins now, keeping the winning entry as
    /// [`Controlling::UntilTurnEnds`] so its timestamp stays in the store and is renumbered with
    /// the others. Returns the controller of the one created last, who may be `player`
    /// ([CR 724.1a]): "Multiple player-controlling effects that affect the same player
    /// overwrite each other. The last one to be created is the one that works." A player who
    /// controls themselves still makes their own decisions ([CR 724.9]): "That player will make
    /// their own decisions and choices as normal." Each of them that gives `player` an extra turn
    /// after this one adds it, the overwritten ones too. With no effects waiting, one AND.
    ///
    /// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
    /// [CR 724.9]: https://yawgatog.com/resources/magic-rules/#R7249
    #[inline]
    pub(crate) fn take_control(&mut self, player: Seat) -> Result<Option<Seat>, Full> {
        if self.kinds.0 & Kinds::CONTROL == 0 {
            return Ok(None);
        }
        Self::cold_take_control(self, player)
    }

    #[cold]
    #[inline(never)]
    fn cold_take_control(&mut self, player: Seat) -> Result<Option<Seat>, Full> {
        let is_turn_control = |e: &ContinuousEffect<L>| {
            matches!(e.payload, Payload::Control(_, Controlling::UntilTurnEnds))
        };
        if self.entries.iter().any(is_turn_control) {
            self.end(|e| !is_turn_control(e));
        }
        let on = |e: &ContinuousEffect<L>| match (e.affected, e.payload) {
            (Affects::Player(p), Payload::Control(controller, Controlling::Waiting(span)))
                if p == player =>
            {
                Some((controller, span))
            }
            _ => None,
        };
        // The entries are in the order they began, so the last is the one created last. It also
        // overwrites the control of a combat phase created before it.
        let last = (self.entries.iter().enumerate())
            .filter_map(|(i, e)| on(e).map(|found| (i, found)))
            .filter(|(_, (_, span))| span.is_turn())
            .last();
        if last.is_none() && !self.entries.iter().any(|e| holds_only_turn_of(e, player)) {
            return Ok(None);
        }
        let mut extra_from_last = None;
        let controller = if let Some((last_idx, (controller, span))) = last {
            // An overwritten control still gives its extra turn: only the control is overwritten.
            for e in &mut self.entries.as_mut_slice()[..last_idx] {
                if matches!(on(e), Some((_, ControlSpan::NextTurnThenExtra))) {
                    e.payload = Payload::Control(player, Controlling::ExtraTurnOnly);
                }
            }
            let entry = &mut self.entries.as_mut_slice()[last_idx];
            if span == ControlSpan::NextTurnThenExtra {
                extra_from_last = Some(ContinuousEffect {
                    payload: Payload::ExtraTurn(None, None),
                    ..*entry
                });
            }
            entry.payload = Payload::Control(controller, Controlling::UntilTurnEnds);
            Some(controller)
        } else {
            None
        };
        let within = last.map_or(0, |(idx, _)| idx);
        let overwritten = self.entries.iter().take(within).filter(|e| on(e).is_some());
        let ending = std::cell::Cell::new(overwritten.count());
        self.add_turns_after_control(player);
        self.end(|e| {
            let ends = on(e).is_some() && ending.get() > 0;
            if ends {
                ending.set(ending.get() - 1);
            }
            !ends
        });
        if let Some(extra) = extra_from_last {
            self.entries.push(extra)?;
            self.kinds.0 |= Kinds::EXTRA_TURN;
        }
        Ok(controller)
    }

    /// Turns each entry that holds an extra turn after `player`'s next turn, which begins now,
    /// into that extra turn. It becomes the store's last entry, because turns added earlier wait
    /// to follow an earlier turn and this one comes "directly after" the turn beginning (see
    /// CR 500.7). The caller counts the store's kinds again ([`Effects::end`]).
    fn add_turns_after_control(&mut self, player: Seat) {
        while let Some(at) = self
            .entries
            .iter()
            .position(|e| holds_only_turn_of(e, player))
        {
            let from = &mut self.entries.as_mut_slice()[at..];
            from.rotate_left(1);
            if let Some(entry) = from.last_mut() {
                entry.payload = Payload::ExtraTurn(None, None);
            }
        }
    }

    /// What a board says of an extra turn that a control of a player's next turn holds, with or
    /// without the control, which a game rebuilt from the board would lose.
    pub(super) fn held_turn_words(&self) -> Option<String> {
        let held = |e: &ContinuousEffect<L>| match (e.affected, e.payload) {
            (
                Affects::Player(player),
                Payload::Control(
                    _,
                    Controlling::Waiting(ControlSpan::NextTurnThenExtra)
                    | Controlling::ExtraTurnOnly,
                ),
            ) => Some(player),
            _ => None,
        };
        let player = self.of(Kinds::CONTROL).iter().find_map(held)?.get();
        Some(format!(
            "an extra turn for player {player} after their next turn"
        ))
    }

    /// `controller` has left the game, which ends their control of other players (see
    /// CR 800.4a). An extra turn after a turn they would have controlled is no control, so its
    /// player still takes it.
    fn keep_turns_after_control_by(&mut self, controller: Seat) {
        for e in self.entries.as_mut_slice() {
            let Affects::Player(player) = e.affected else {
                continue;
            };
            let promised = Controlling::Waiting(ControlSpan::NextTurnThenExtra);
            if matches!(e.payload, Payload::Control(p, when) if p == controller && when == promised)
            {
                e.payload = Payload::Control(player, Controlling::ExtraTurnOnly);
            }
        }
    }

    /// Has the turns added, skipped and controlled that wait under `from` wait under `to`, who takes
    /// their turns with them ([`State::pass_on_turns_of_departed`]).
    pub(crate) fn pass_on_turns(&mut self, from: Seat, to: Seat) {
        for entry in self.entries.as_mut_slice() {
            let of_turns = matches!(
                entry.payload,
                Payload::ExtraTurn(..) | Payload::Control(..) | Payload::OneTime(OneTime::Skip(_))
            );
            if of_turns && matches!(entry.affected, Affects::Player(player) if player == from) {
                entry.affected = Affects::Player(to);
            }
        }
    }

    /// Applies the control waiting for `player`'s combat phase, which begins now, that was
    /// created last (see CR 724.1a), and returns its controller, or none if no control waits.
    /// Its entry then keeps `resumes`, who decides for `player` once the phase ends.
    #[cold]
    #[inline(never)]
    fn take_combat_control(&mut self, player: Seat, resumes: Seat) -> Option<Seat> {
        let waits = |e: &ContinuousEffect<L>| match (e.affected, e.payload) {
            (
                Affects::Player(p),
                Payload::Control(controller, Controlling::Waiting(ControlSpan::NextCombatPhase)),
            ) if p == player => Some(controller),
            _ => None,
        };
        let last = self.entries.iter().rposition(|e| waits(e).is_some())?;
        let entry = &mut self.entries.as_mut_slice()[last];
        let controller = waits(entry)?;
        entry.payload = Payload::Control(resumes, Controlling::UntilCombatEnds);
        self.end(|e| waits(e).is_none());
        Some(controller)
    }

    /// Ends the control of `player`'s combat phase, which ends now, and returns who decides for
    /// them again, or none if no such control was under way ([CR 724.2]): some cards "allow a
    /// player to control another player for a limited duration."
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    #[cold]
    #[inline(never)]
    fn end_combat_control(&mut self, player: Seat) -> Option<Seat> {
        let under_way = |e: &ContinuousEffect<L>| match (e.affected, e.payload) {
            (Affects::Player(p), Payload::Control(resumes, Controlling::UntilCombatEnds))
                if p == player =>
            {
                Some(resumes)
            }
            _ => None,
        };
        let resumes = self.entries.iter().find_map(under_way)?;
        self.end(|e| under_way(e).is_none());
        Some(resumes)
    }
}

impl<L: Layout> State<L> {
    /// The timestamp of the player-controlling effect currently controlling `player`'s turn (or
    /// combat phase), if any ([CR 724.1a]). One bit test when no control effect is active.
    ///
    /// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
    #[inline]
    pub fn turn_control_timestamp(&self, player: Seat) -> Option<u16> {
        if self.effects.kinds.0 & Kinds::CONTROL == 0 {
            return None;
        }
        self.cold_turn_control_timestamp(player)
    }

    #[cold]
    #[inline(never)]
    fn cold_turn_control_timestamp(&self, player: Seat) -> Option<u16> {
        self.effects
            .of(Kinds::CONTROL)
            .iter()
            .filter_map(|e| match (e.affected, e.payload) {
                (Affects::Player(p), Payload::Control(_, Controlling::UntilTurnEnds))
                    if self.takes_turn_with(player, p) =>
                {
                    Some(e.timestamp)
                }
                (Affects::Player(p), Payload::Control(_, Controlling::UntilCombatEnds))
                    if self.turn.controller.is_some() && self.takes_turn_with(player, p) =>
                {
                    Some(e.timestamp)
                }
                _ => None,
            })
            .max()
    }

    /// What a board says of a player-controlling effect still waiting, which a game rebuilt from
    /// the board would lose (see [CR 724.1b]): "any pending player-controlling effects wait until
    /// the player who would be affected actually takes a turn." A checkpoint says it only where
    /// it has nothing else to say, so it is no part of [`State::off_board`], which comes first.
    ///
    /// [CR 724.1b]: https://yawgatog.com/resources/magic-rules/#R7241b
    pub fn waiting_control_words(&self) -> Option<String> {
        let waiting = |e: &ContinuousEffect<L>| match (e.affected, e.payload) {
            (Affects::Player(player), Payload::Control(_, Controlling::Waiting(_))) => Some(player),
            _ => None,
        };
        let player = self.effects.of(Kinds::CONTROL).iter().find_map(waiting)?;
        Some(format!("{WAITING_CONTROL_WORDS} {}", player.get()))
    }

    /// The active player's combat phase begins: a control waiting for it applies, and its
    /// controller sees what that player sees (see [CR 724.4]). With no effects waiting, one AND.
    ///
    /// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    #[inline]
    pub(crate) fn begin_combat_control(&mut self) {
        if self.effects.kinds.0 & Kinds::CONTROL == 0 {
            return;
        }
        let active = self.turn.active;
        let resumes = self.turn.controller.unwrap_or(active);
        if let Some(controller) = self.effects.take_combat_control(active, resumes) {
            let controls = controller != active || self.shares_turns();
            self.set_turn_controller(controls.then_some(controller));
        }
    }

    /// The combat phase ends, and with it a control of the active player during that phase
    /// alone. A player who controls the whole turn controls them again, unless that player has
    /// left the game (see CR 800.4b).
    #[inline]
    pub(crate) fn release_combat_control(&mut self) {
        if self.effects.kinds.0 & Kinds::CONTROL == 0 {
            return;
        }
        let active = self.turn.active;
        if let Some(resumes) = self.effects.end_combat_control(active) {
            let resumes = Some(resumes).filter(|&p| p != active && self.players().contains(p));
            self.set_turn_controller(resumes);
        }
    }

    /// Makes `controller` the player who decides for the active player, and for their teammates where
    /// teams share their turns (see CR 805.8), and shows them what those players see (see [CR 724.4]). What the active player learns from then on, the
    /// controller learns too (`State::sharer`).
    ///
    /// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    pub(crate) fn set_turn_controller(&mut self, controller: Option<Seat>) {
        self.turn.controller = controller;
        if let Some(controller) = controller {
            for player in self.active_players().in_seat_order() {
                let seen = self.knowledge[player.index()];
                self.knowledge[controller.index()] |= seen;
            }
        }
    }

    /// Starts control of `player` by `controller` for part of a resolution (see [CR 724.2]), as
    /// [`vellum_card::ControlSpan::WhileSearching`] and [`vellum_card::ControlSpan::ThisResolution`]
    /// do, and shows the controller what that player sees (see [CR 724.4]). It overwrites the
    /// control before it, which is returned so that a nested one can restore it. A player who
    /// controls themselves decides normally (see [CR 724.9]).
    ///
    /// A controller who is controlled by another player at that moment has this choice made for them
    /// too (see [CR 724.5]): "While controlling another player, a player makes all choices and decisions
    /// the controlled player is allowed to make or is told to make by the rules or by any objects."
    /// So whoever decides for `controller` decides for `player`, who may be `player`: a
    /// player made to cast Word of Command on the one who commanded it.
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    /// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    /// [CR 724.9]: https://yawgatog.com/resources/magic-rules/#R7249
    pub fn begin_scoped_control(&mut self, player: Seat, controller: Seat) -> Option<(Seat, Seat)> {
        let prev = self.turn.scoped_control;
        let decides = self.decider(controller);
        if self.shares_turns() {
            self.begin_scoped_control_of_team(player, controller, decides);
            return prev;
        }
        if controller == player {
            self.turn.scoped_control = None;
            return prev;
        }
        if decides != player {
            self.turn.scoped_control = Some((player, decides));
        } else if prev.is_some_and(|(other, _)| other == player) {
            self.turn.scoped_control = None;
        }
        let seen = self.knowledge[player.index()];
        self.knowledge[controller.index()] |= seen;
        self.knowledge[decides.index()] |= seen;
        prev
    }

    /// Ends the current control of part of a resolution and restores `prev`, the one before it.
    pub fn end_scoped_control(&mut self, prev: Option<(Seat, Seat)>) {
        self.turn.scoped_control = prev;
    }

    /// `spell` begins to resolve: a control of a player that waits for it applies (see
    /// [CR 724.2], [`vellum_card::ControlSpan::ThatSpellResolving`]) until the resolution ends it
    /// ([`State::end_scoped_control`]). With no effects waiting, one AND.
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    #[inline]
    pub fn begin_control_of_resolution(&mut self, spell: Option<ObjectRef<L>>) {
        if self.effects.kinds.0 & Kinds::CONTROL != 0
            && let Some(spell) = spell
        {
            self.cold_control_of_resolution(spell);
        }
    }

    #[cold]
    #[inline(never)]
    fn cold_control_of_resolution(&mut self, spell: ObjectRef<L>) {
        let on = Affects::object(spell);
        // The entries are in the order they began: the last overwrites the others (see CR 724.1a).
        let last = (self.effects.of(Kinds::CONTROL).iter())
            .filter(|e| e.affected == on)
            .filter_map(|e| {
                if let Payload::Control(by, Controlling::AsItResolves(player)) = e.payload {
                    Some((player, by))
                } else {
                    None
                }
            })
            .last();
        if let Some((player, by)) = last {
            self.begin_scoped_control(player, by);
        }
    }

    /// [`State::begin_scoped_control`] where teams share their turns (see [CR 805.8]): "If an effect
    /// causes a player to control another player, the first player controls the affected player's
    /// team." A controller on that team still decides for their teammates.
    ///
    /// [CR 805.8]: https://yawgatog.com/resources/magic-rules/#R8058
    #[cold]
    #[inline(never)]
    fn begin_scoped_control_of_team(&mut self, player: Seat, controller: Seat, decides: Seat) {
        self.turn.scoped_control = Some((player, decides));
        for player in self.team(player).in_seat_order() {
            let seen = self.knowledge[player.index()];
            self.knowledge[controller.index()] |= seen;
            self.knowledge[decides.index()] |= seen;
        }
    }

    /// Ends every continuous effect that gives `player`, who has left the game, control of an
    /// object or of a player (see [CR 800.4a]): "any effects which give that player control of
    /// any objects or players end." It ends every effect on `player` too: a rule changed for
    /// them, a shield, an extra turn or a player-controlling effect waiting for their turn,
    /// which no longer has anyone to apply to (see [CR 800.4k]): "If a player who has left the
    /// game would begin a turn, that turn doesn't begin." A ban that they made on a set of creatures
    /// is kept for them but is of the creatures, so it lasts as long as it says: "creatures can't
    /// attack this turn" ([`vellum_card::Governed::started_group`]). So does a shield they made about
    /// damage to or by a group of permanents or to anything ([`super::Shield::outlasts_controller`]),
    /// and a change of damage from any source to anything ([`super::DamageEffect::is_everyones`]).
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    /// [CR 800.4k]: https://yawgatog.com/resources/magic-rules/#R8004k
    #[cold]
    #[inline(never)]
    pub fn end_effects_of_departed(&mut self, t: &GameTable, player: Seat) {
        self.effects.keep_turns_after_control_by(player);
        let done = self.effects.end(|e| match (e.affected, e.payload) {
            // What dealt damage this turn did, whoever controlled it: the note ends with the turn.
            // So was a spell cast this turn, whoever cast it.
            (_, Payload::DamageSource(_) | Payload::SpellCast(..)) => true,
            (
                Affects::Player(p),
                Payload::Rule(id) | Payload::RuleBy(id, _) | Payload::RuleWith(id, _),
            ) if p == player => t.rule(id).what.started_group().is_some(),
            (Affects::Player(p), Payload::Prevent(shield)) if p == player => {
                shield.outlasts_controller()
            }
            (Affects::Player(p), Payload::Damage(change)) if p == player => change.is_everyones(),
            (Affects::Player(p), _) if p == player => false,
            // The player has no further untap step.
            (_, Payload::OneTime(OneTime::SkipUntapOf(p) | OneTime::ReturnAsUntaps(p)))
                if p == player =>
            {
                false
            }
            // A control of this combat phase stays, to say that it ends with the phase
            // (`State::release_combat_control`). So does an extra turn that is held without a control,
            // whose player has not left.
            (_, Payload::Control(_, Controlling::UntilCombatEnds | Controlling::ExtraTurnOnly)) => {
                true
            }
            (_, Payload::Layer(LayerChange::Control(p)) | Payload::Control(p, _)) => p != player,
            _ => true,
        });
        self.settle_ended(done);
        // "As long as an opponent has three or more poison counters" no longer reads theirs,
        // even if no permanent leaves with them.
        self.flags.derived_dirty = true;
        // A turn they were controlling goes back to its player (see CR 800.4b: "If a player
        // would be controlled by a player who has left the game, they aren't.").
        if self.turn.controller == Some(player) {
            self.turn.controller = None;
        }
        if matches!(self.turn.scoped_control, Some((a, b)) if a == player || b == player) {
            self.turn.scoped_control = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::bitboard::Bitboard;
    use crate::event::Sink;
    use crate::ids::{CardId, CardIx, Seat, Slot, SlotId};
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::state::{Continuous, Duration, State, TurnStep};
    use vellum_card::ControlSpan;

    /// Starts a player-controlling effect: `by` controls `whom` during their next turn.
    fn control(s: &mut State<Small>, whom: Seat, by: Seat) {
        control_during(s, whom, by, ControlSpan::NextTurn);
    }

    fn control_during(s: &mut State<Small>, whom: Seat, by: Seat, span: ControlSpan) {
        let control = Continuous::Control {
            controlled: whom,
            controller: by,
            span,
        };
        s.start_effect(CardIx::FIRST, control, Duration::Indefinite)
            .unwrap();
    }

    /// CR 724.1: the effect waits for the controlled player's turn, gives the controller
    /// that turn's decisions, and ends as the turn after begins. The opponent's turn in
    /// between is not controlled.
    #[test]
    fn the_controlled_turn_is_the_next_one_the_player_takes() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        assert_eq!(s.begin_turn(&t).unwrap(), Seat::P0);
        control(&mut s, Seat::P1, Seat::P0);
        assert_eq!(s.decider(Seat::P1), Seat::P1, "it waits for P1's turn");

        assert_eq!(s.begin_turn(&t).unwrap(), Seat::P1);
        assert_eq!(s.turn().controller(), Some(Seat::P0));
        assert_eq!(s.decider(Seat::P1), Seat::P0);
        // CR 724.8: the controller still makes their own decisions.
        assert_eq!(s.decider(Seat::P0), Seat::P0);
        assert!(
            s.turn_control_timestamp(Seat::P1).is_some(),
            "the turn's control entry stays until the next turn begins"
        );

        s.begin_turn(&t).unwrap();
        assert_eq!(s.turn_control_timestamp(Seat::P1), None);
        assert!(s.effects().is_empty(), "the next turn ended the entry");
        s.begin_turn(&t).unwrap();
        assert_eq!(s.turn().active(), Seat::P1);
        assert_eq!(
            (s.turn().controller(), s.decider(Seat::P1)),
            (None, Seat::P1)
        );
    }

    /// The active players of the next `n` turns, each with who decides for them.
    fn turns(s: &mut State<Small>, n: usize) -> Vec<(Seat, Seat)> {
        let t = crate::rule_changes::fixtures::table();
        (0..n)
            .map(|_| {
                let active = s.begin_turn(&t).unwrap();
                (active, s.decider(active))
            })
            .collect()
    }

    const MINE: (Seat, Seat) = (Seat::P0, Seat::P0);
    const THEIRS: (Seat, Seat) = (Seat::P1, Seat::P1);
    const CONTROLLED: (Seat, Seat) = (Seat::P1, Seat::P0);

    /// CR 500.7: the extra turn is "directly after the specified turn", which is the controlled
    /// one, and nobody controls it. A skipped turn uses up neither (CR 724.1b).
    #[test]
    fn an_extra_turn_follows_the_controlled_turn() {
        for skipped in [false, true] {
            let mut s = State::<Small>::empty(Profile::EXACT);
            s.set_starting_player(Seat::P0);
            assert_eq!(turns(&mut s, 1), [MINE]);
            control_during(&mut s, Seat::P1, Seat::P0, ControlSpan::NextTurnThenExtra);
            if skipped {
                s.skip_turn();
                assert_eq!(turns(&mut s, 1), [MINE]);
            }
            assert_eq!(turns(&mut s, 5), [CONTROLLED, THEIRS, MINE, THEIRS, MINE]);
            assert!(s.effects().is_empty());
        }
    }

    /// CR 500.7: turns that were added after the turn before the controlled one come after the
    /// extra turn, even when they were created later than the instruction to control.
    #[test]
    fn an_extra_turn_after_the_controlled_turn_comes_before_those_waiting() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        s.set_starting_player(Seat::P0);
        assert_eq!(turns(&mut s, 1), [MINE]);
        control_during(&mut s, Seat::P1, Seat::P0, ControlSpan::NextTurnThenExtra);
        for player in [Seat::P0, Seat::P1] {
            let extra = Continuous::ExtraTurn(player, None, None);
            s.start_effect(CardIx::FIRST, extra, Duration::Indefinite)
                .unwrap();
        }
        assert_eq!(
            turns(&mut s, 5),
            [CONTROLLED, THEIRS, MINE, THEIRS, MINE],
            "P1's added turn, the turn after it, P0's added turn, and the turn order"
        );
    }

    /// A board that a game is rebuilt from holds no effects, so it says that the extra turn after
    /// the controlled one would be lost, also when the controller has left.
    #[test]
    fn a_held_extra_turn_is_said_to_be_lost_from_a_board() {
        let t = crate::rule_changes::fixtures::table();
        let mut s = State::<Small>::empty(Profile::EXACT);
        s.set_starting_player(Seat::P0);
        assert_eq!(turns(&mut s, 1), [MINE]);
        let gone = Seat::P2;
        control_during(&mut s, Seat::P1, gone, ControlSpan::NextTurnThenExtra);
        let held = Some("an extra turn for player 1 after their next turn");
        assert_eq!(s.stores_lingering(&t).as_deref(), held);
        s.end_effects_of_departed(&t, gone);
        assert_eq!(s.stores_lingering(&t).as_deref(), held);
        turns(&mut s, 2);
        assert_eq!(s.stores_lingering(&t), None);

        // A control that holds no extra turn is said too, until its turn takes it.
        for span in [ControlSpan::NextTurn, ControlSpan::NextCombatPhase] {
            control_during(&mut s, Seat::P1, Seat::P0, span);
            let waiting = Some("a waiting control of player 1");
            assert_eq!(s.waiting_control_words().as_deref(), waiting);
            s.end_effects_of_departed(&t, Seat::P0);
            assert_eq!(s.waiting_control_words(), None);
        }
        control(&mut s, Seat::P1, Seat::P0);
        turns(&mut s, 2);
        assert_eq!(s.waiting_control_words(), None);
    }

    /// CR 724.1a: only the control created last works, but each instruction gives its extra turn.
    #[test]
    fn an_overwritten_control_still_gives_its_extra_turn() {
        let then_extra = ControlSpan::NextTurnThenExtra;
        for (last, by, extras) in [
            (ControlSpan::NextTurn, Seat::P1, 1),
            (then_extra, Seat::P0, 2),
        ] {
            let mut s = State::<Small>::empty(Profile::EXACT);
            s.set_starting_player(Seat::P0);
            assert_eq!(turns(&mut s, 1), [MINE]);
            control_during(&mut s, Seat::P1, Seat::P0, then_extra);
            control_during(&mut s, Seat::P1, by, last);
            let mut expected = vec![(Seat::P1, by)];
            expected.extend(vec![THEIRS; extras]);
            expected.push(MINE);
            assert_eq!(turns(&mut s, extras + 2), expected);
            assert!(s.effects().is_empty());
        }
    }

    /// CR 800.4a: the control ends as its controller leaves the game, and an older control of the
    /// same player is no longer overwritten. The extra turn is no control, so it stays.
    #[test]
    fn a_departed_controllers_extra_turn_stays() {
        let t = crate::rule_changes::fixtures::table();
        let mut s = State::<Small>::empty(Profile::EXACT);
        s.set_starting_player(Seat::P0);
        assert_eq!(turns(&mut s, 1), [MINE]);
        control(&mut s, Seat::P1, Seat::P0);
        let gone = Seat::P2;
        control_during(&mut s, Seat::P1, gone, ControlSpan::NextTurnThenExtra);
        s.end_effects_of_departed(&t, gone);
        assert_eq!(turns(&mut s, 3), [CONTROLLED, THEIRS, MINE]);

        control_during(&mut s, Seat::P1, Seat::P0, ControlSpan::NextTurnThenExtra);
        s.end_effects_of_departed(&t, Seat::P1);
        assert!(s.effects().is_empty(), "the affected player's own turn");
    }

    /// CR 724.1a: the last effect created works; CR 724.9: a player who controls themself
    /// decides for themself.
    #[test]
    fn the_last_effect_created_works() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        s.begin_turn(&t).unwrap();
        control(&mut s, Seat::P1, Seat::P0);
        control(&mut s, Seat::P1, Seat::P1);
        s.begin_turn(&t).unwrap();
        assert_eq!(s.turn().controller(), None);
        assert!(s.turn_control_timestamp(Seat::P1).is_some());
        assert_eq!(s.effects().len(), 1, "only the winning self-control stays");

        control(&mut s, Seat::P0, Seat::P0);
        control(&mut s, Seat::P0, Seat::P1);
        s.begin_turn(&t).unwrap();
        assert_eq!(s.decider(Seat::P0), Seat::P1);
    }

    /// CR 724.2: a control of the next combat phase begins with that phase and ends with it.
    #[test]
    fn a_combat_control_lasts_for_one_combat_phase() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        s.begin_turn(&t).unwrap();
        control_during(&mut s, Seat::P1, Seat::P0, ControlSpan::NextCombatPhase);
        // P0's own combat phase leaves it waiting.
        let _ = s.begin_step(TurnStep::BeginningOfCombat);
        assert_eq!(s.turn().controller(), None);
        s.end_combat();

        s.begin_turn(&t).unwrap();
        assert_eq!(s.decider(Seat::P1), Seat::P1, "it waits for combat");
        for step in [TurnStep::BeginningOfCombat, TurnStep::DeclareAttackers] {
            let _ = s.begin_step(step);
            assert_eq!(s.decider(Seat::P1), Seat::P0);
        }
        s.end_combat();
        assert_eq!(s.decider(Seat::P1), Seat::P1);
        assert!(s.effects().is_empty());

        let _ = s.begin_step(TurnStep::BeginningOfCombat);
        assert_eq!(
            s.decider(Seat::P1),
            Seat::P1,
            "a second combat phase is free"
        );
    }

    /// CR 724.1a: a control of the whole turn overwrites a combat phase's created before it, and
    /// is overwritten during combat by one created after it.
    #[test]
    fn a_turn_control_and_a_combat_control_overwrite_each_other() {
        let combat = ControlSpan::NextCombatPhase;
        for turn_last in [true, false] {
            let mut s = State::<Small>::empty(Profile::EXACT);
            let t = crate::rule_changes::fixtures::table();
            s.set_starting_player(Seat::P0);
            s.begin_turn(&t).unwrap();
            if turn_last {
                control_during(&mut s, Seat::P1, Seat::P1, combat);
                control(&mut s, Seat::P1, Seat::P0);
            } else {
                control(&mut s, Seat::P1, Seat::P0);
                control_during(&mut s, Seat::P1, Seat::P1, combat);
            }
            s.begin_turn(&t).unwrap();
            assert_eq!(s.decider(Seat::P1), Seat::P0);
            let _ = s.begin_step(TurnStep::BeginningOfCombat);
            let during = if turn_last { Seat::P0 } else { Seat::P1 };
            assert_eq!(s.decider(Seat::P1), during);
            s.end_combat();
            assert_eq!(s.decider(Seat::P1), Seat::P0, "the turn's control resumes");
        }
    }

    /// CR 724.1a: the active turn-control entry keeps its creation timestamp for the whole turn,
    /// ends when the next turn begins or its controller leaves, and works with extra-turn controls.
    #[test]
    fn turn_control_keeps_its_timestamp_for_the_turn() {
        let t = crate::rule_changes::fixtures::table();
        let mut s = State::<Small>::empty(Profile::EXACT);
        s.set_starting_player(Seat::P0);
        s.begin_turn(&t).unwrap();
        let earlier = s.next_timestamp();
        control_during(&mut s, Seat::P1, Seat::P0, ControlSpan::NextTurnThenExtra);
        let later = s.next_timestamp();
        assert_eq!(s.turn_control_timestamp(Seat::P1), None);

        s.begin_turn(&t).unwrap();
        let ts = s.turn_control_timestamp(Seat::P1).expect("active control");
        assert_eq!(ts, earlier);
        assert!(ts < later);
        assert_eq!(s.turn_control_timestamp(Seat::P0), None);
        s.end_effects_of_departed(&t, Seat::P0);
        assert_eq!(s.turn_control_timestamp(Seat::P1), None);
        // The extra turn after P1's controlled turn still happens even after P0 departs.
        assert_eq!(turns(&mut s, 1), [THEIRS]);
        assert!(s.effects().is_empty());
    }

    /// CR 724.4: the controller knows what the controlled player knows during the turn, and
    /// keeps knowing it after.
    #[test]
    fn the_controller_sees_what_the_controlled_player_sees() {
        let [seen, later] = [Slot::from_index(3), Slot::from_index(4)];
        let mut s = State::<Small>::empty(Profile::EXACT);
        let t = crate::rule_changes::fixtures::table();
        s.set_starting_player(Seat::P0);
        s.begin_turn(&t).unwrap();
        s.board().set_known(Seat::P1, seen, true);
        control(&mut s, Seat::P1, Seat::P0);
        assert!(!s.knows(Seat::P0, seen));

        s.begin_turn(&t).unwrap();
        assert!(s.knows(Seat::P0, seen));
        s.look(&mut Sink::default(), Seat::P1, Bitboard::single(later));
        assert!(s.knows(Seat::P0, later));
        assert!(!s.knows(Seat::P1, Slot::from_index(5)));

        s.begin_turn(&t).unwrap();
        assert!(s.knows(Seat::P0, seen) && s.knows(Seat::P0, later));
        assert_eq!(
            s.knowledge()[Seat::P0.index()] & Bitboard::single(seen),
            Bitboard::single(seen)
        );
    }
}
