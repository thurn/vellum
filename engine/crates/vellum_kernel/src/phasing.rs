//! Phasing (see [CR 702.26]): the mutators that phase permanents out and in.
//!
//! A phased-out permanent keeps its slot, its zone (the battlefield), its incarnation and
//! everything the stores hold about it: its counters, memos, effects and attachments. It leaves
//! the battlefield list, its owner's battlefield zone set and so the layer results, and joins
//! the state's set of phased-out permanents. Everything that walks the battlefield or reads a
//! zone set therefore passes over it, and since nothing changes zone, nothing triggers as though
//! it left or entered (see [CR 702.26d]): "The phasing event doesn't actually cause a permanent to
//! change zones or control, even though it's treated as though it's not on the battlefield and
//! not under its controller's control while it's phased out. Zone-change triggers don't trigger
//! when a permanent phases in or out."
//!
//! A game with nothing phased out reads one empty set, in the untap step and as a permanent
//! leaves the battlefield. One in which nothing can have the keyword phasing also tests one
//! capability in the untap step.
//!
//! Implements: none. The mutators update the battlefield and phased-out records together.
//!
//! [CR 702.26]: https://yawgatog.com/resources/magic-rules/#R70226
//! [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::layout::Number as _;
use crate::memos::Memo;
use crate::observation::Observation;
use crate::player_set::PlayerSet;
use crate::reference::Permanents;
use crate::seating::Seating as _;
use crate::state::{Flag, State, Zone};
use crate::store::Duration;
use crate::table::GameTable;
use crate::trackers::{Count, Trackers};
use vellum_card::Span;

/// Phased-out slots selected to phase in. Use within the current instruction.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct PhasedOut<L: Layout>(Bitboard<L::Slot>);

impl<L: Layout> PhasedOut<L> {
    /// Whether there are any permanents to phase in.
    #[inline]
    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    /// The selected slots, for a batch event or a query.
    #[inline]
    pub fn slots(self) -> Bitboard<L::Slot> {
        self.0
    }
}

impl<L: Layout> State<L> {
    /// The phased-out permanents.
    #[inline]
    pub fn phased_out(&self) -> Bitboard<L::Slot> {
        self.phased_out
    }

    /// The permanents that phase out as `permanents` do: those, and everything attached to them
    /// (see [CR 702.26g]).
    ///
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    pub fn phasing_out_with(&self, permanents: Permanents<L>) -> Bitboard<L::Slot> {
        self.with_attached(permanents.slots(), self.in_zone(Zone::Battlefield))
    }

    /// Phases out the selected permanents and, with them, everything attached to them
    /// (see [CR 702.26g]): "When a permanent phases out, any Auras, Equipment, or Fortifications
    /// attached to that permanent phase out at the same time. This alternate way of phasing out
    /// is known as phasing out “indirectly.”" Each is removed from combat (see [CR 702.26b]): "A
    /// permanent that phases out is removed from combat." No event, as it is no zone change
    /// (see CR 702.26d): the rules raise [`crate::event::MatchedEvent::PhasesOut`] for a card that
    /// asks for it.
    ///
    /// Each permanent that phases out directly remembers who controlled it if that is not its
    /// base controller ([`Memo::PhasedOutUnder`]), since that player's untap step phases it in
    /// ([`State::phasing_in_for`]). One that phased out directly before, and is attached to a
    /// permanent that phases out now, remembers it too, so that it doesn't wait for that one.
    ///
    /// # Panics
    ///
    /// In debug builds, while the layer results are stale.
    ///
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    pub fn phase_out(&mut self, t: &GameTable, permanents: Permanents<L>) -> Result<(), Full> {
        let all = self.phasing_out_with(permanents);
        // See CR 702.26h: "If an object would simultaneously phase out directly and indirectly, it
        // just phases out indirectly." So a permanent phases out directly when what it is
        // attached to, if anything, stays.
        for slot in all.iter() {
            let o = self.object(slot).clone();
            if o.attached_to.is_some_and(|host| all.contains(host)) {
                continue;
            }
            let under = self.controller(slot);
            if under != o.base_controller {
                self.remember(slot, Memo::PhasedOutUnder(under))?;
            }
        }
        // What phased out directly before, attached to one of these, still phases in by itself
        // (see CR 702.26i). The memo tells it from what phases out indirectly now.
        let before = self.phased_out;
        for slot in before.iter() {
            let o = self.object(slot);
            let under = o.base_controller;
            if o.attached_to.is_some_and(|host| all.contains(host))
                && self.phased_out_under(slot).is_none()
            {
                self.remember(slot, Memo::PhasedOutUnder(under))?;
            }
        }
        self.record_departing_sources(t, all.iter())?;
        self.end_held_by_phasing(all);
        // See CR 506.4: "A creature that's removed from combat stops being an attacking,
        // blocking, blocked, and/or unblocked creature." The creatures in combat with it stay
        // in combat, related to nothing, as when a permanent leaves the battlefield.
        for slot in all.iter() {
            let permanent = self.permanent_at(slot).expect("a permanent phasing out");
            self.remove_from_combat(permanent);
        }
        for slot in all.iter() {
            if self.has_preparations() {
                self.remove_prepare_copy(slot)?;
            }
            self.leave_battlefield(slot);
            let o = self.object_mut(slot);
            o.flags.set(Flag::PhasedOut, true);
            let owner = o.pile_seat().index();
            self.zones.members[owner][Zone::Battlefield.index()].remove(slot);
            self.phased_out.insert(slot);
        }
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// Ends what lasts until the next turn of a player who has left, or until a point in it, and
    /// passes on what phased out under them, as the turn goes from `last` to `next` past the seat
    /// where theirs would have begun. See [CR 800.4m]: "When a player leaves the game, any
    /// continuous effects with durations that last until that player's next turn or until a
    /// specific point in that turn will last until that turn would have begun." See [CR 702.26n]: "If a
    /// phased-out permanent phased out under the control of a player who has left the game,
    /// that permanent phases in during the next untap step after that player's next turn
    /// would have begun." Each then waits for `next`'s untap step.
    ///
    /// [CR 702.26n]: https://yawgatog.com/resources/magic-rules/#R70226n
    /// [CR 800.4m]: https://yawgatog.com/resources/magic-rules/#R8004m
    #[cold]
    #[inline(never)]
    pub(crate) fn pass_departed_turns(
        &mut self,
        t: &GameTable,
        last: Seat,
        next: Seat,
        trackers: &mut Trackers<L>,
    ) -> Result<(), Full> {
        let seats = self.seated().union(self.seating.left());
        let mut passed = PlayerSet::NOBODY;
        // A team that shares its turns took its last one together, and takes the next one together.
        let ended = self.turn_team(last);
        for seat in self.seating.in_turn_order(seats, last) {
            if ended.contains(seat) {
                continue;
            }
            if self.takes_turn_with(seat, next) {
                break;
            }
            passed.insert(seat);
        }
        for seat in Seat::ALL.into_iter().filter(|&seat| passed.contains(seat)) {
            self.expire(Duration::until_your_next_turn(seat));
            self.expire(Duration::until_your_next_end_step(seat));
            self.expire(Duration::until_your_next_upkeep(seat));
            self.expire(Duration::end_of_your_next_upkeep(seat));
            self.expire(Duration::until_next_untap_step(seat));
            self.expire(Duration::end_of_your_next_turn(seat));
            self.expire(Duration::during_next_turn(seat));
            self.expire(Duration::through_next_turns_combat(seat));
        }
        // The turn of a teammate who has left begins with `next`'s, so what they did in their last
        // one ends here too, and what phased out under them waits for this untap step.
        passed = passed.union(self.turn_team(next).intersection(self.seating.left()));
        for seat in passed.in_seat_order() {
            // What they did during their last turn is no longer found (see
            // [CR 800.4i]): "If an effect requires information from the game about actions
            // players have taken during their “last turn,” it can find the actions that
            // were taken by a player who has left the game only until that player’s next
            // turn after leaving the game would have begun."
            //
            // [CR 800.4i]: https://yawgatog.com/resources/magic-rules/#R8004i
            for (_, kept) in Count::OWN_TURN {
                if let Some(place) = t.tally_place(kept, Span::ThisTurn) {
                    trackers.set_place(usize::from(place), seat, L::Count::ZERO);
                }
            }
        }
        for slot in self.phased_out.iter() {
            let base = self.object(slot).base_controller;
            let under = self.phased_out_under(slot).unwrap_or(base);
            if self.players().contains(under)
                || !passed.contains(under)
                || self.phased_out_indirectly(slot)
            {
                continue;
            }
            self.forget_phased_out_under(Bitboard::single(slot));
            // The memo also tells that it phased out directly, which matters while what it is
            // attached to is phased out ([`State::phased_out_indirectly`]).
            let host_out = |host| self.phased_out.contains(host);
            if next != base || self.object(slot).attached_to.is_some_and(host_out) {
                self.remember(slot, Memo::PhasedOutUnder(next))?;
            }
        }
        Ok(())
    }

    /// Phases in the selected permanents (see [CR 702.26c]): "If a permanent phases
    /// in, its status changes to “phased in.” The game once again treats it as though it
    /// exists." Each is as it was: tapped or untapped, with its counters, attachments and
    /// timestamp. One attached to a permanent that stays phased out phases in unattached
    /// (see [CR 702.26i]): "An Aura, Equipment, or Fortification that phased out directly will phase
    /// in attached to the object or player it was attached to when it phased out, if that object
    /// is still in the same zone or that player is still in the game. If not, that Aura,
    /// Equipment, or Fortification phases in unattached." One whose object left the battlefield
    /// was unattached as it left. No zone change
    /// happens (see CR 702.26d): the rules raise [`crate::event::MatchedEvent::PhasesIn`] for a card
    /// that asks for it.
    ///
    /// [CR 702.26c]: https://yawgatog.com/resources/magic-rules/#R70226c
    /// [CR 702.26i]: https://yawgatog.com/resources/magic-rules/#R70226i
    pub fn phase_in(&mut self, permanents: PhasedOut<L>) -> Result<(), Full> {
        let slots = permanents.slots();
        self.phased_out &= !slots;
        let tapped = self.phases_in_tapped();
        for slot in slots.iter() {
            self.return_to_battlefield(slot)?;
            let staying = self.phased_out;
            let o = self.object_mut(slot);
            o.flags.set(Flag::PhasedOut, false);
            if tapped.contains(slot) {
                o.flags.set(Flag::Tapped, true);
            }
            if o.attached_to.is_some_and(|host| staying.contains(host)) {
                o.attached_to = None;
            }
            let owner = o.pile_seat().index();
            self.zones.members[owner][Zone::Battlefield.index()].insert(slot);
        }
        self.forget_phased_out_under(slots);
        self.forget_phased_out_until(slots);
        self.forget_current_sources(slots);
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// The phased-out permanents that phase in during `player`'s untap step (see [CR 502.1]):
    /// "all phased-out permanents that the active player controlled when they phased out phase
    /// in." Those that phased out indirectly come with what they are attached to
    /// (see [CR 702.26g]): "An Aura, Equipment, or Fortification that phased out indirectly won't
    /// phase in by itself, but instead phases in along with the permanent it's attached to."
    ///
    /// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    pub fn phasing_in_for(&self, player: Seat) -> PhasedOut<L> {
        self.phasing_in_but(player, Bitboard::EMPTY)
    }

    /// [`State::phasing_in_for`] without the permanents of `held`, which can't phase in now, and
    /// without what phased out indirectly with one of them.
    pub fn phasing_in_but(&self, player: Seat, held: Bitboard<L::Slot>) -> PhasedOut<L> {
        let out = self.phased_out;
        if out.is_empty() {
            return PhasedOut(out);
        }
        let direct = out.filter(|slot| {
            let base = self.object(slot).base_controller;
            !held.contains(slot)
                && !self.phased_out_indirectly(slot)
                && self.takes_turn_with(self.phased_out_under(slot).unwrap_or(base), player)
        });
        self.phasing_in_among(direct)
    }

    /// The phased-out permanents of `slots`, with what phased out indirectly with them: those that
    /// phase in as the permanent they waited for leaves the battlefield
    /// ([`Memo::PhasedOutUntil`]).
    pub fn phasing_in_among(&self, slots: Bitboard<L::Slot>) -> PhasedOut<L> {
        let out = self.phased_out;
        let waiting = out.filter(|slot| self.phased_out_indirectly(slot));
        PhasedOut(self.with_attached(slots & out, waiting))
    }

    /// Whether the phased-out permanent in `slot` phased out indirectly, so that it phases in
    /// along with what it is attached to (see [CR 702.26g]): "An Aura, Equipment, or
    /// Fortification that phased out indirectly won't phase in by itself, but instead phases in
    /// along with the permanent it's attached to." One that phased out directly, and whose host
    /// phased out later, has a [`Memo::PhasedOutUnder`].
    ///
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    pub fn phased_out_indirectly(&self, slot: L::Slot) -> bool {
        (self.object(slot).attached_to).is_some_and(|host| self.phased_out.contains(host))
            && self.phased_out_under(slot).is_none()
    }

    /// Has the phased-out permanents of `active`, whose turn begins, count as under their control
    /// since then, as [`State::reset_permanents_for_turn`] does for the others. One that phases
    /// in later in the turn can then attack (see [CR 702.26d]): "Effects that check a phased-in
    /// permanent's history won't treat the phasing event as having caused the permanent to leave
    /// or enter the battlefield or its controller's control."
    ///
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    pub fn reset_phased_out_for_turn(&mut self, active: Seat) {
        for slot in self.phased_out.iter() {
            let base = self.object(slot).base_controller;
            if self.takes_turn_with(self.phased_out_under(slot).unwrap_or(base), active) {
                self.object_mut(slot).flags.set(Flag::SummoningSick, false);
            }
        }
    }

    /// `slots` and every object among `among` attached to one of them, or to one attached to
    /// one of them, and so on.
    fn with_attached(
        &self,
        slots: Bitboard<L::Slot>,
        among: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        let mut all = slots;
        loop {
            let more = among.filter(|slot| {
                !all.contains(slot)
                    && (self.object(slot).attached_to).is_some_and(|host| all.contains(host))
            });
            if more.is_empty() {
                return all;
            }
            all |= more;
        }
    }
}

impl<L: Layout> Observation<'_, L> {
    /// The phased-out permanents: public, as the battlefield is (see [CR 400.2]): "Public zones are
    /// zones in which all players can see the cards' faces".
    ///
    /// [CR 400.2]: https://yawgatog.com/resources/magic-rules/#R4002
    #[inline]
    pub fn phased_out(&self) -> Bitboard<L::Slot> {
        self.shown().phased_out()
    }
}
