//! The game as it was before the spell being cast was proposed, kept while the cast may still be
//! undone, so that undoing it gives back everything the proposal took: permissions, uses of
//! once-each-turn abilities, abilities that triggered and the card's place in its zone.
//!
//! Implements: none. The rules say which casts may be undone, and when (see CR 734.1).
//!
//! Only [`Large`](crate::Large) keeps one, in a box, so a [`Small`](crate::Small) state has no room
//! for it and pays nothing for it: a cast that needs one is [`Full`] there, which widens the game.

use std::hash::{Hash, Hasher};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId as _};
use crate::layout::{Layout, Number as _, Queue as _, Small};
use crate::object::Object;
use crate::relayout::{Relayout, number, queue};
use crate::state::{Count, Flag, State};
use crate::subgame::OuterGame as _;
use crate::table::GameTable;

/// One turn count added while casting a spell or putting an ability on the stack, kept until the
/// cast finishes so taking it back subtracts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CastCount<L: Layout = Small> {
    pub count: Count,
    pub player: Seat,
    pub by: L::Count,
}

impl<L: Layout> Default for CastCount<L> {
    fn default() -> Self {
        Self {
            count: Count::SpellsCast,
            player: Seat::P0,
            by: L::Count::ZERO,
        }
    }
}

impl<L: Layout> Relayout for CastCount<L> {
    type In<M: Layout> = CastCount<M>;

    fn relayout<M: Layout>(&self) -> CastCount<M> {
        CastCount {
            count: self.count,
            player: self.player,
            by: number(self.by),
        }
    }
}

/// Turn counts and a waiting-trigger mark raised by the unfinished spell or ability on top of the
/// stack, dropped if it is taken back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CastRaised<L: Layout = Small> {
    pub(crate) counts: L::Queue<CastCount<L>, 4>,
    pub(crate) triggers: bool,
}

impl Copy for CastRaised<Small> {}

impl<L: Layout> Hash for CastRaised<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.counts.hash(h);
        self.triggers.hash(h);
    }
}

impl<L: Layout> CastRaised<L> {
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        !self.triggers && self.counts.is_empty()
    }
}

impl<L: Layout> Relayout for CastRaised<L> {
    type In<M: Layout> = CastRaised<M>;

    fn relayout<M: Layout>(&self) -> CastRaised<M> {
        CastRaised {
            counts: queue(self.counts.as_slice(), CastCount::relayout),
            triggers: self.triggers,
        }
    }
}

impl<L: Layout> State<L> {
    /// Marks waiting triggers queued at or after `from` as raised by the unfinished spell or
    /// ability on top of the stack, so [`State::undo_cast_raised`] drops them if it is taken back.
    #[cold]
    #[inline(never)]
    pub fn mark_cast_triggers(&mut self, from: usize) {
        let added = &mut self.triggers.as_mut_slice()[from..];
        if added.is_empty() {
            return;
        }
        for trigger in added {
            trigger.of.controller.mark_during_cast();
        }
        self.cast_raised.triggers = true;
    }

    /// Records the waiting triggers queued since `waiting` and the turn count `by` added to
    /// `player`'s `count` as raised by the unfinished spell or ability on top of the stack, so
    /// [`State::undo_cast_raised`] drops them if it is taken back.
    #[cold]
    #[inline(never)]
    pub fn note_cast_raised(
        &mut self,
        waiting: usize,
        count: Count,
        player: Seat,
        by: L::Count,
    ) -> Result<(), Full> {
        self.mark_cast_triggers(waiting);
        if !by.is_zero() {
            self.cast_raised
                .counts
                .push(CastCount { count, player, by })?;
        }
        Ok(())
    }

    /// Commits everything the unfinished spell or ability raised once it finishes announcing or
    /// casting, clearing the unfinished-cast marks.
    #[inline]
    pub fn commit_cast_raised(&mut self) {
        if !self.cast_raised.is_empty() {
            self.clear_cast_raised();
        }
    }

    #[cold]
    #[inline(never)]
    fn clear_cast_raised(&mut self) {
        if self.cast_raised.triggers {
            for trigger in self.triggers.as_mut_slice() {
                trigger.of.controller.clear_during_cast();
            }
            self.cast_raised.triggers = false;
        }
        self.cast_raised.counts.clear();
    }

    /// Drops the waiting triggers and subtracts the turn counts that the unfinished spell or
    /// ability raised since it was begun, leaving earlier triggers and triggers raised by a
    /// player leaving intact.
    #[cold]
    #[inline(never)]
    pub fn undo_cast_raised(&mut self, t: &GameTable) {
        if self.cast_raised.triggers {
            self.retain_triggers(|trigger| !trigger.of.controller.is_during_cast());
            self.cast_raised.triggers = false;
        }
        while let Some(raised) = self.cast_raised.counts.pop() {
            self.uncount_by(t, raised.count, raised.player, raised.by);
        }
    }

    /// Checks whether the saved before-cast game and unfinished-cast counts fit layout `M`.
    pub(crate) fn before_cast_fits<M: Layout>(
        &self,
        t: &GameTable,
    ) -> Result<(), crate::fit::Misfit> {
        if let Some(before) = self.before_cast.get() {
            if !M::Outer::SUPPORTED {
                return Err(crate::fit::Misfit::BeforeCast);
            }
            before.fits::<M>(t)?;
        }
        crate::fit::room(
            "cast counts",
            self.cast_raised.counts.len(),
            <M::Queue<CastCount<M>, 4> as crate::layout::Queue<_>>::CAPACITY,
        )?;
        for raised in self.cast_raised.counts.iter() {
            crate::fit::fits_number::<M::Count>("cast count", raised.by.to_i64())?;
        }
        Ok(())
    }

    /// Keeps a copy of the game as it is, for [`State::undo_cast`].
    ///
    /// # Errors
    ///
    /// If this layout keeps none.
    #[cold]
    #[inline(never)]
    pub fn keep_before_cast(&mut self) -> Result<(), Full> {
        if !L::Outer::SUPPORTED {
            return Err(Full::here());
        }
        debug_assert!(!self.may_undo_cast(), "a cast proposed during another");
        // Casting a spell changes nothing in a game that waits for this one to end.
        let suspended = std::mem::take(&mut self.outer);
        let before = self.clone();
        self.outer = suspended;
        self.before_cast.put(before);
        Ok(())
    }

    /// Whether the game as it was before the spell being cast is kept.
    #[inline]
    pub fn may_undo_cast(&self) -> bool {
        self.before_cast.get().is_some()
    }

    /// The game as it was before the spell being cast, if it is kept, taken out of this one: a player
    /// who leaves the game leaves it there too, and then it is put back
    /// ([`State::put_before_cast`]).
    #[inline]
    pub fn take_before_cast(&mut self) -> Option<Self> {
        self.before_cast.take()
    }

    /// Puts back what [`State::take_before_cast`] took.
    pub fn put_before_cast(&mut self, before: Self) {
        self.before_cast.put(before);
    }

    /// Forgets the game as it was before the spell being cast, which can't be undone any more.
    #[inline]
    pub fn forget_before_cast(&mut self) {
        if L::Outer::SUPPORTED && self.may_undo_cast() {
            self.before_cast = Default::default();
        }
    }

    /// Makes the game what it was before the spell being cast, if that is kept, and says whether it
    /// was. What the players have learned since stays known to them, and the random streams and the
    /// budgets go on from where they are.
    #[cold]
    #[inline(never)]
    pub fn undo_cast(&mut self) -> bool {
        let Some(mut before) = self.before_cast.take() else {
            return false;
        };
        before.agree_on_hidden(self);
        let there: Bitboard<L::Slot> = L::Slot::all()
            .filter(|&slot| before.object(slot) != &Object::EMPTY)
            .collect();
        for player in self.seated().in_seat_order() {
            let learned = self.knowledge[player.index()] & there;
            before.knowledge[player.index()] |= learned;
        }
        before.rng = self.rng;
        before.budgets = self.budgets;
        before.profile = self.profile;
        before.outer = std::mem::take(&mut self.outer);
        before.settle_question();
        *self = before;
        true
    }

    /// Makes each hidden card and secret choice of the kept game what it is in this one, whose hidden
    /// cards were dealt anew for a player who does not know them
    /// ([`crate::Observation::determinize`]).
    pub(crate) fn redeal_before_cast(&mut self) {
        if let Some(mut before) = self.before_cast.take() {
            before.agree_on_hidden(self);
            before.rng = self.rng;
            self.before_cast.put(before);
        }
    }

    /// Gives each card of this game, an earlier state of `now`, the identity it has there. A card
    /// keeps its slot as it changes zones, so the two differ only where one of them was dealt anew,
    /// or where a card nobody knew was settled ([`crate::chance`]).
    fn agree_on_hidden(&mut self, now: &Self) {
        let mut changed = Bitboard::EMPTY;
        for slot in L::Slot::all() {
            let (was, is) = (self.object(slot), now.object(slot));
            if [was, is]
                .iter()
                .any(|o| *o == &Object::EMPTY || o.is_token())
            {
                continue;
            }
            let card = now.card_really_is(slot);
            if self.card_really_is(slot) == card {
                continue;
            }
            if was.flags.has(Flag::Copy) {
                self.deal_card_really_is(slot, card);
            } else {
                self.object_mut(slot).card = card;
            }
            changed.insert(slot);
        }
        self.adopt_first_owners(changed, now);
        self.agree_on_secrets(now);
    }
}
