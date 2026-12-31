//! What the Memos store does as tokens leave a stack for a slot of their own
//! ([`State::split_token_stack`]).
//!
//! Implements: none. Keeps the memos about each token of a stack alike.

use super::{Link, Memo, Memos, Remembered};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::ObjectRef;
#[cfg(doc)]
use crate::state::State;

impl<L: Layout> Memo<L> {
    /// This memo about the tokens `to`, which have just left the stack `from`, if it is linked to
    /// that stack and an object can remember several objects in this way: each token of a stack
    /// that dealt a permanent damage dealt it. A link to the one object that did something, as an
    /// exiled card has to the permanent it returns after, stays with the tokens that stay, since
    /// a token is taken off its stack before it does such a thing.
    fn of_split(mut self, from: ObjectRef<L>, to: ObjectRef<L>) -> Option<Self> {
        let before = self;
        let link = self.link_mut().filter(|link| link.is(from))?;
        *link = Link::to(to);
        (!self.same_variant(before)).then_some(self)
    }
}

impl<L: Layout> Memos<L> {
    /// Has each object that remembers the token stack `from` remember `to` too, tokens that have
    /// just left it, and has `to` remember what the stack does. Says whether `to` remembers
    /// anything.
    pub(crate) fn split(&mut self, from: ObjectRef<L>, to: ObjectRef<L>) -> Result<bool, Full> {
        for i in 0..self.entries.len() {
            let entry = self.entries.as_slice()[i];
            if let Some(memo) = entry.memo.of_split(from, to) {
                self.entries.push(Remembered { memo, ..entry })?;
            }
        }
        let mut remembers = false;
        for i in 0..self.entries.len() {
            let entry = self.entries.as_slice()[i];
            if entry.slot == from.slot {
                self.entries.push(Remembered {
                    slot: to.slot,
                    ..entry
                })?;
                remembers = true;
            }
        }
        Ok(remembers)
    }

    /// Whether every memo that is linked to each token of the stack `from` has one that says the
    /// same of `to`: what [`Memos::split`] leaves, for the check of a split in debug builds.
    pub(crate) fn name_alike(&self, from: ObjectRef<L>, to: ObjectRef<L>) -> bool {
        let named_as = |from, to| {
            self.entries.iter().all(|entry| {
                (entry.memo.of_split(from, to)).is_none_or(|memo| {
                    self.entries
                        .iter()
                        .any(|e| *e == Remembered { memo, ..*entry })
                })
            })
        };
        named_as(from, to) && named_as(to, from)
    }
}
