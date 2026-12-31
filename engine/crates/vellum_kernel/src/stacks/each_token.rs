//! Reading a set of slots by what each slot stands for: [`State::each_token`] counts every token
//! of a stack, and [`State::unstacked`] claims that there is no stack. The third word,
//! [`Bitboard::one_per_stack`], counts a stack once on purpose.
//!
//! Implements: none. Multiplies by the token stack multiplicities of the parent module.

use super::{MAX_MULTIPLICITY, StackedSet, TokenMultiplicity};
use crate::bitboard::{Bitboard, OnePerStack};
use crate::layout::Layout;
use crate::state::State;

/// Slots of which each counts as many times as it has tokens ([`State::each_token`]).
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct EachToken<'a, L: Layout> {
    state: &'a State<L>,
    slots: Bitboard<L::Slot>,
    /// A stacked slot of `slots`, one token of which is left out ([`State::each_other_token`]).
    but: Option<L::Slot>,
}

impl<L: Layout> State<L> {
    /// The objects in `slots`, every token of a stack counted.
    ///
    /// This is the right word wherever a rule counts or adds up creatures, permanents or tokens,
    /// or asks whether there is exactly one: each token of a stack is an object of its own. It
    /// costs one test more than [`Bitboard`]'s own methods while nothing in `slots` is stacked,
    /// and nothing in [`crate::Small`]. When in doubt, use this one.
    ///
    /// Use [`Bitboard::one_per_stack`] where the code means the slot, and [`State::unstacked`]
    /// for cards in a hand, a library or a graveyard.
    #[inline]
    pub const fn each_token(&self, slots: Bitboard<L::Slot>) -> EachToken<'_, L> {
        EachToken {
            state: self,
            slots,
            but: None,
        }
    }

    /// `slots` without the slot of `this`, unless it holds a twin of `this`: a token is another
    /// object than one that shares its slot, so the slot then stands for those twins. Read what
    /// is in it with [`State::each_other_token`].
    #[inline]
    #[must_use]
    pub fn others(&self, mut slots: Bitboard<L::Slot>, this: L::Slot) -> Bitboard<L::Slot> {
        if !L::Multiplicity::SUPPORTED || self.multiplicity(this) <= 1 {
            slots.remove(this);
        }
        slots
    }

    /// Every token of `slots` but one of the slot `this`: what "another", "each other" and "no
    /// other" name, said of an object in `this`.
    #[inline]
    pub fn each_other_token(&self, slots: Bitboard<L::Slot>, this: L::Slot) -> EachToken<'_, L> {
        let slots = self.others(slots, this);
        EachToken {
            state: self,
            but: slots.contains(this).then_some(this),
            slots,
        }
    }

    /// The cards in `slots`, none of which is a stack of tokens.
    ///
    /// This is the right word for cards in a zone that never holds a stack, such as a hand, a
    /// library, a graveyard or exile: a token has no stack once it leaves the battlefield. Use
    /// [`State::each_token`] for permanents, even where a stack seems unlikely.
    ///
    /// # Panics
    ///
    /// Panics in a debug build if one of `slots` holds more than one token.
    #[inline]
    pub fn unstacked(&self, slots: Bitboard<L::Slot>) -> OnePerStack<L::Slot> {
        debug_assert!(
            !self.each_token(slots).any_stacked(),
            "a stack of tokens among cards that were said to have none"
        );
        slots.one_per_stack()
    }
}

impl<L: Layout> EachToken<'_, L> {
    /// Whether some slot holds more than one token. Always false in [`crate::Small`], where the
    /// compiler then drops the code for stacks.
    #[inline]
    fn any_stacked(self) -> bool {
        L::Multiplicity::SUPPORTED && self.state.stacked.intersects(self.slots)
    }

    /// How many objects there are, at most [`MAX_MULTIPLICITY`].
    #[inline]
    pub fn count(self) -> u64 {
        if !self.any_stacked() {
            return u64::from(self.slots.count());
        }
        self.slots.iter().fold(0u64, |acc, slot| {
            acc.saturating_add(self.tokens(true, slot))
                .min(MAX_MULTIPLICITY)
        })
    }

    /// Whether there are two objects or more.
    #[inline]
    pub fn several(self) -> bool {
        if self.but.is_some() {
            return self.count() > 1;
        }
        self.any_stacked() || self.slots.several()
    }

    /// Whether `f` holds for at least `n` objects. It stops counting at `n`.
    #[inline]
    pub fn at_least(self, n: usize, f: impl Fn(L::Slot) -> bool) -> bool {
        if !self.any_stacked() {
            return self.slots.at_least(n, f);
        }
        let mut left = u64::try_from(n).unwrap_or(u64::MAX);
        left == 0
            || self.slots.iter().any(|slot| {
                if f(slot) {
                    left = left.saturating_sub(self.tokens(true, slot));
                }
                left == 0
            })
    }

    /// The only object, and nothing for any other number of them: never a slot that holds two
    /// tokens.
    #[inline]
    pub fn sole(self) -> Option<L::Slot> {
        if self.any_stacked() {
            return None;
        }
        self.slots.sole()
    }

    /// The saturating sum of `f` over the objects, where `f` gives the amount of one token.
    #[inline]
    pub fn sum(self, f: impl Fn(L::Slot) -> u64) -> u64 {
        if !self.any_stacked() {
            return (self.slots.iter()).fold(0u64, |acc, slot| acc.saturating_add(f(slot)));
        }
        self.slots.iter().fold(0u64, |acc, slot| {
            acc.saturating_add(f(slot).saturating_mul(self.tokens(true, slot)))
        })
    }

    /// Combines what each slot adds, in any order. `add` is given the slot and how many tokens it
    /// holds.
    #[inline]
    pub fn fold<T>(self, initial: T, add: impl Fn(T, L::Slot, u64) -> T) -> T {
        let stacked = self.any_stacked();
        self.slots.iter().fold(initial, |acc, slot| {
            add(acc, slot, self.tokens(stacked, slot))
        })
    }

    /// The value of each slot, in sorted order. `map` is given the slot and how many tokens it
    /// holds, and a stack has one value: put the number of tokens in it where that matters.
    pub fn sorted<T: Ord>(self, map: impl Fn(L::Slot, u64) -> T) -> Vec<T> {
        let stacked = self.any_stacked();
        self.slots
            .sorted(|slot| map(slot, self.tokens(stacked, slot)))
    }

    /// How many tokens `slot` holds, without reading the object if `stacked` says that no slot
    /// holds several.
    #[inline]
    fn tokens(self, stacked: bool, slot: L::Slot) -> u64 {
        if stacked {
            self.state.multiplicity(slot) - u64::from(self.but == Some(slot))
        } else {
            1
        }
    }
}
