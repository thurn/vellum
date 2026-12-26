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
//! [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
//! [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
//! [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
//!
//! Implements: CR 724.1a, CR 724.2, CR 724.9

use crate::effects::one_time::OneTime;
use vellum_card::ControlSpan;

use super::{Affects, ContinuousEffect, Effects, Kinds, LayerChange, Payload};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

/// When a player-controlling effect applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Controlling {
    /// It waits for the affected player's next turn or combat phase.
    Waiting(ControlSpan),
    /// A control of this combat phase alone is under way. As the phase ends, the entry's player
    /// decides for the affected player again: the player who controls their whole turn, or
    /// they themselves.
    UntilCombatEnds,
}

impl<L: Layout> Effects<L> {
    /// Ends every player-controlling effect waiting for `player`'s turn, which begins now,
    /// and returns the controller of the one created last, unless that is `player`
    /// ([CR 724.1a]): "Multiple player-controlling effects that affect the same player
    /// overwrite each other. The last one to be created is the one that works." A player who
    /// controls themselves still makes their own decisions ([CR 724.9]): "That player will make
    /// their own decisions and choices as normal." With no effects waiting, one AND.
    ///
    /// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
    /// [CR 724.9]: https://yawgatog.com/resources/magic-rules/#R7249
    #[inline]
    pub(crate) fn take_control(&mut self, player: Seat) -> Option<Seat> {
        if self.kinds.0 & Kinds::CONTROL == 0 {
            return None;
        }
        Self::cold_take_control(self, player)
    }

    #[cold]
    #[inline(never)]
    fn cold_take_control(&mut self, player: Seat) -> Option<Seat> {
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
        let (last, (controller, _)) = (self.entries.iter().enumerate())
            .filter_map(|(i, e)| on(e).map(|found| (i, found)))
            .filter(|(_, (_, span))| *span == ControlSpan::NextTurn)
            .last()?;
        let overwritten = self
            .entries
            .iter()
            .take(last + 1)
            .filter(|e| on(e).is_some());
        let ending = std::cell::Cell::new(overwritten.count());
        self.end(|e| {
            let ends = on(e).is_some() && ending.get() > 0;
            if ends {
                ending.set(ending.get() - 1);
            }
            !ends
        });
        (controller != player).then_some(controller)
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
            self.set_turn_controller((controller != active).then_some(controller));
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

    /// Makes `controller` the player who decides for the active player, and shows them what
    /// that player sees (see [CR 724.4]). What the active player learns from then on, the
    /// controller learns too (`State::sharer`).
    ///
    /// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    pub(crate) fn set_turn_controller(&mut self, controller: Option<Seat>) {
        self.turn.controller = controller;
        if let Some(controller) = controller {
            let seen = self.knowledge[self.turn.active.index()];
            self.knowledge[controller.index()] |= seen;
        }
    }

    /// Ends every continuous effect that gives `player`, who has left the game, control of an
    /// object or of a player (see [CR 800.4a]): "any effects which give that player control of
    /// any objects or players end." It ends every effect on `player` too: a rule changed for
    /// them, a shield, an extra turn or a player-controlling effect waiting for their turn,
    /// which no longer has anyone to apply to (see [CR 800.4k]): "If a player who has left the
    /// game would begin a turn, that turn doesn't begin." A ban that they made on a set of creatures
    /// is kept for them but is of the creatures, so it lasts as long as it says: "creatures can't
    /// attack this turn" ([`vellum_card::Governed::started_group`]).
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    /// [CR 800.4k]: https://yawgatog.com/resources/magic-rules/#R8004k
    #[cold]
    #[inline(never)]
    pub fn end_effects_of_departed(&mut self, t: &GameTable, player: Seat) {
        let done = self.effects.end(|e| match (e.affected, e.payload) {
            // What dealt damage this turn did, whoever controlled it: the note ends with the turn.
            (_, Payload::DamageSource(_)) => true,
            (Affects::Player(p), Payload::Rule(id) | Payload::RuleBy(id, _)) if p == player => {
                t.rule(id).what.started_group().is_some()
            }
            (Affects::Player(p), _) if p == player => false,
            // The player has no further untap step for a permanent to stay tapped through.
            (_, Payload::OneTime(OneTime::SkipUntapOf(p))) if p == player => false,
            // A control of this combat phase stays, to say that it ends with the phase
            // (`State::release_combat_control`).
            (_, Payload::Control(_, Controlling::UntilCombatEnds)) => true,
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
        assert!(s.effects().is_empty(), "the turn took the effect");

        s.begin_turn(&t).unwrap();
        s.begin_turn(&t).unwrap();
        assert_eq!(s.turn().active(), Seat::P1);
        assert_eq!(
            (s.turn().controller(), s.decider(Seat::P1)),
            (None, Seat::P1)
        );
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
        assert!(s.effects().is_empty());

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
