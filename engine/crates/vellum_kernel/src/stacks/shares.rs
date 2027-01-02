//! The triggered abilities of a stack of tokens, each of which belongs to one of the tokens, as some
//! of the tokens leave the stack.
//!
//! Implements: none. Keeps count of whose ability each copy in a batch is.

use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::stack::{AbilityRef, StackItem, TriggeredAbility};
use crate::state::{ObjectRef, PendingTrigger, State};

use super::TriggerBatch as _;

/// How many of `count` more copies go to the tokens that left, `take` of `tokens`, once `before`
/// copies of the same ability have been shared out. The first copies are theirs.
fn share(before: u64, count: u64, take: u64, tokens: u64) -> u64 {
    let until = |copies: u64| {
        let of_them = (u128::from(copies) * u128::from(take)).div_ceil(tokens.into());
        u64::try_from(of_them).expect("a share of the copies")
    };
    until(before.saturating_add(count)) - until(before)
}

/// The entries of a list of batched abilities as they were, to find one of them again once copies of
/// some have been set apart. A split of a stack of tokens sets apart the copies of the token that
/// leaves ([`State::split_token_stack`]), and a target or a new choice sets one copy apart, each in an
/// entry beside the rest, so whoever holds a place across either asks here where it is now.
#[derive(Clone, Debug)]
pub struct Places {
    /// How many copies each entry stood for. The parts of an entry stand for as many together.
    copies: Vec<u64>,
}

impl Places {
    /// How many copies the entry at `place` stood for.
    pub fn copies(&self, place: usize) -> u64 {
        self.copies[place]
    }

    /// Where the entry that was at `place` is, in a list whose entries now stand for `copies`: the
    /// first of its parts if it has several.
    ///
    /// # Panics
    ///
    /// Panics if something other than setting copies apart has changed the list.
    fn find(&self, copies: impl Iterator<Item = u64>, place: usize) -> usize {
        let before: u128 = self.copies[..place]
            .iter()
            .map(|&count| u128::from(count))
            .sum();
        let mut met = 0;
        for (now, count) in copies.enumerate() {
            if met == before && count > 0 {
                return now;
            }
            met += u128::from(count);
        }
        panic!("no entry after {before} copies: the list has changed otherwise")
    }
}

impl<L: Layout> State<L> {
    /// The entries of the stack as they are now ([`Places`]). In a layout with no batches no copies are
    /// set apart, and it keeps nothing.
    pub fn stack_places(&self) -> Places {
        let kept = if L::Batch::SUPPORTED {
            self.stack.as_slice()
        } else {
            &[]
        };
        Places {
            copies: kept.iter().map(|entry| entry.batch.count()).collect(),
        }
    }

    /// Where the entry of the stack is that was at `place` when `before` was taken.
    pub fn stack_place_since(&self, before: &Places, place: usize) -> usize {
        if !L::Batch::SUPPORTED || self.stack.len() == before.copies.len() {
            return place;
        }
        before.find(self.stack.iter().map(|entry| entry.batch.count()), place)
    }

    /// The abilities waiting to be put on the stack, as [`State::stack_places`] keeps the stack.
    pub fn trigger_places(&self) -> Places {
        Places {
            copies: self.trigger_copies().collect(),
        }
    }

    /// The copies that each waiting ability stands for. One that waits behind another counts as
    /// none, since it is repeated for each part of a batch that is set apart
    /// ([`PendingTrigger::hearing`]).
    fn trigger_copies(&self) -> impl Iterator<Item = u64> {
        self.triggers.iter().map(|waiting| {
            if waiting.info.awaits_stack_entry() {
                0
            } else {
                waiting.batch.count()
            }
        })
    }

    /// Where the waiting ability is that was at `place` when `before` was taken.
    pub fn trigger_place_since(&self, before: &Places, place: usize) -> usize {
        before.find(self.trigger_copies(), place)
    }

    /// Gives the `take` tokens `to`, which have just left the stack `from` of `tokens`, their own
    /// copies of each batch of abilities that all of those tokens triggered
    /// ([`super::TriggerBatch::per_member`]), or that another permanent triggered once per token of
    /// `from` with `info.object == Some(from)`, waiting or on the stack. Without this the copies
    /// would all resolve for the tokens that stay, some of them twice.
    ///
    /// The copies nearest to the top of the stack are shared out first, so that the next one to
    /// resolve is that of a token that left. The split-off tokens have already had the copies in
    /// `had` leave the stack.
    pub(super) fn share_triggers(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
        take: u64,
        tokens: u64,
        had: Option<(AbilityRef<L, TriggeredAbility>, u64)>,
    ) -> Result<(), Full> {
        // The copies met so far of each ability of the stack.
        let mut met: Vec<_> = had.into_iter().collect();
        for place in (0..self.stack.len()).rev() {
            let entry = &self.stack.as_slice()[place];
            let StackItem::Triggered { of, info } = entry.item else {
                continue;
            };
            let is_source = of.source == Some(from) && entry.batch.per_member();
            let is_object = !is_source
                && info.object == Some(from)
                && !entry.batch.per_member()
                && entry.batch.count() >= tokens;
            if !is_source && !is_object {
                continue;
            }
            let theirs = share(
                note(&mut met, of, entry.batch.count()),
                entry.batch.count(),
                take,
                tokens,
            );
            if theirs > 0 {
                let place = self.part_stack_entry(place, theirs)?;
                if let StackItem::Triggered { of, info } =
                    &mut self.stack.as_mut_slice()[place].item
                {
                    if is_source {
                        of.source = Some(to);
                    } else {
                        info.object = Some(to);
                    }
                }
            }
        }
        met.clear();
        let mut at = 0;
        while at < self.triggers.len() {
            let waiting = self.triggers.as_slice()[at];
            let (count, per_member) = (waiting.batch.count(), waiting.batch.per_member());
            let is_source = waiting.of.source == Some(from) && per_member;
            let is_object =
                !is_source && waiting.info.object == Some(from) && !per_member && count >= tokens;
            if is_source || is_object {
                let theirs = share(note(&mut met, waiting.of, count), count, take, tokens);
                let batch = |count| L::Batch::of(count, per_member).expect("a part of a batch");
                let parted = theirs > 0 && theirs < count;
                let hearing = PendingTrigger::hearing(self.triggers.as_slice(), at).len();
                if parted {
                    let mut rest = waiting;
                    rest.batch = batch(count - theirs);
                    self.triggers.insert(at + 1 + hearing, rest)?;
                    // What triggered as the whole batch did triggered as each part did.
                    for behind in 0..hearing {
                        let heard = self.triggers.as_slice()[at + 1 + behind];
                        self.triggers.insert(at + 2 + hearing + behind, heard)?;
                    }
                }
                if theirs > 0 {
                    let part = &mut self.triggers.as_mut_slice()[at];
                    if is_source {
                        part.of.source = Some(to);
                    } else {
                        part.info.object = Some(to);
                    }
                    part.batch = batch(theirs);
                }
                at += if parted { hearing + 1 } else { 0 };
            }
            at += 1;
        }
        Ok(())
    }
}

/// Adds `count` copies of the ability `of` to those `met`, and says how many there were before.
fn note<T: PartialEq>(met: &mut Vec<(T, u64)>, of: T, count: u64) -> u64 {
    if let Some((_, copies)) = met.iter_mut().find(|(ability, _)| *ability == of) {
        let before = *copies;
        *copies = before.saturating_add(count);
        return before;
    }
    met.push((of, count));
    0
}
