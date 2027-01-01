//! Copy-on-write token stacks and batched triggers for [`crate::Large`] states.
//!
//! Implements: none. Stores token stack multiplicities and trigger batch counts.
//!
//! Only [`crate::Large`] holds stacks or batches: [`crate::Small`] uses `()` for
//! [`Layout::Multiplicity`], [`Layout::StackedMask`], and [`Layout::Batch`], so
//! `State<Small>` pays zero bytes and zero branches on hot paths.

use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::num::NonZeroU64;

use vellum_card::Zone;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::{LargeSlot, Seat, SlotId};
use crate::layout::{Layout, Queue, Small};
use crate::query::Copiable;
use crate::stack::{
    AbilityTarget, PendingTrigger, Shares, StackEntry, StackItem, StackShares, Target,
};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// Largest token stack multiplicity or trigger batch count represented in [`crate::Large`].
///
/// Capped at `i64::MAX` so counts always fit in signed 64-bit arithmetic without overflow.
pub const MAX_MULTIPLICITY: u64 = i64::MAX.cast_unsigned();

/// A layout's storage for how many identical tokens a single slot represents
/// ([`Layout::Multiplicity`]).
pub trait TokenMultiplicity: Copy + Default + Debug + Eq + Hash + Send + Sync {
    /// Whether this layout can store a multiplicity greater than 1.
    const SUPPORTED: bool;
    /// A multiplicity of 1, used for ordinary unstacked objects.
    const ONE: Self;

    /// The number of identical objects represented by this slot (at least 1).
    fn get(self) -> u64;

    /// Builds a multiplicity for `count`, clamping to [`MAX_MULTIPLICITY`] in layouts that
    /// support stacks. Returns `None` if `count == 0` or if `count > 1` is unsupported.
    fn of(count: u64) -> Option<Self>;

    /// Hashes the multiplicity only when greater than 1, so unstacked states keep their hash.
    #[inline]
    fn hash_if_stacked<H: Hasher>(self, h: &mut H) {
        if Self::SUPPORTED && self.get() > 1 {
            self.hash(h);
        }
    }
}

/// [`Small`]'s multiplicity: always 1, occupying zero bytes.
impl TokenMultiplicity for () {
    const SUPPORTED: bool = false;
    const ONE: Self = ();

    #[inline]
    fn get(self) -> u64 {
        1
    }

    #[inline]
    fn of(count: u64) -> Option<Self> {
        (count == 1).then_some(())
    }
}

/// [`crate::Large`]'s multiplicity: a non-zero count capped at [`MAX_MULTIPLICITY`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StackCount(NonZeroU64);

impl Default for StackCount {
    #[inline]
    fn default() -> Self {
        Self::ONE
    }
}

impl TokenMultiplicity for StackCount {
    const SUPPORTED: bool = true;
    const ONE: Self = StackCount(NonZeroU64::MIN);

    #[inline]
    fn get(self) -> u64 {
        self.0.get()
    }

    #[inline]
    fn of(count: u64) -> Option<Self> {
        NonZeroU64::new(count.min(MAX_MULTIPLICITY)).map(StackCount)
    }
}

/// A layout's bitset of slots whose multiplicity is greater than 1 ([`Layout::StackedMask`]).
pub trait StackedSet<S: SlotId>: Copy + Default + Debug + Eq + Hash + Send + Sync {
    /// Whether no slot in the state is stacked.
    fn is_empty(&self) -> bool;

    /// Whether any slot in `bits` is stacked.
    fn intersects(&self, bits: Bitboard<S>) -> bool;

    /// Whether `slot` is stacked.
    fn contains(&self, slot: S) -> bool;

    /// Marks `slot` as having multiplicity greater than 1.
    fn insert(&mut self, slot: S);

    /// Marks `slot` as having multiplicity 1.
    fn remove(&mut self, slot: S);

    /// The set of stacked slots as a bitboard.
    fn as_bitboard(&self) -> Bitboard<S>;

    /// Builds a stacked set from a bitboard, or `None` if non-empty in a layout without stacks.
    fn from_bitboard(bits: Bitboard<S>) -> Option<Self>;
}

/// [`Small`]'s stacked mask: always empty, occupying zero bytes.
impl<S: SlotId> StackedSet<S> for () {
    #[inline]
    fn is_empty(&self) -> bool {
        true
    }

    #[inline]
    fn intersects(&self, _bits: Bitboard<S>) -> bool {
        false
    }

    #[inline]
    fn contains(&self, _slot: S) -> bool {
        false
    }

    #[inline]
    fn insert(&mut self, _slot: S) {}

    #[inline]
    fn remove(&mut self, _slot: S) {}

    #[inline]
    fn as_bitboard(&self) -> Bitboard<S> {
        Bitboard::EMPTY
    }

    #[inline]
    fn from_bitboard(bits: Bitboard<S>) -> Option<Self> {
        bits.is_empty().then_some(())
    }
}

/// [`crate::Large`]'s stacked mask: a bitboard over all large slots.
impl StackedSet<LargeSlot> for Bitboard<LargeSlot> {
    #[inline]
    fn is_empty(&self) -> bool {
        Bitboard::is_empty(*self)
    }

    #[inline]
    fn intersects(&self, bits: Bitboard<LargeSlot>) -> bool {
        !(*self & bits).is_empty()
    }

    #[inline]
    fn contains(&self, slot: LargeSlot) -> bool {
        Bitboard::contains(*self, slot)
    }

    #[inline]
    fn insert(&mut self, slot: LargeSlot) {
        Bitboard::insert(self, slot);
    }

    #[inline]
    fn remove(&mut self, slot: LargeSlot) {
        Bitboard::remove(self, slot);
    }

    #[inline]
    fn as_bitboard(&self) -> Bitboard<LargeSlot> {
        *self
    }

    #[inline]
    fn from_bitboard(bits: Bitboard<LargeSlot>) -> Option<Self> {
        Some(bits)
    }
}

/// A layout's storage for batched identical triggers or stack entries ([`Layout::Batch`]).
pub trait TriggerBatch: Copy + Default + Debug + Eq + Hash + Send + Sync {
    /// Whether this layout can store a batch count greater than 1 or a per-member flag.
    const SUPPORTED: bool;
    /// An unbatched trigger or stack entry (`count == 1`, `per_member == false`).
    const ONE: Self;

    /// How many identical instances this batch represents (at least 1).
    fn count(self) -> u64;

    /// Whether each member of a stacked source triggers independently.
    fn per_member(self) -> bool;

    /// Builds a batch record, clamping `count` to [`MAX_MULTIPLICITY`] in layouts that support
    /// batching. Returns `None` if `count == 0` or if batching is unsupported.
    fn of(count: u64, per_member: bool) -> Option<Self>;

    /// Whether this entry carries non-default batch information.
    #[inline]
    fn is_batched(self) -> bool {
        self.count() > 1 || self.per_member()
    }

    /// Hashes the batch only when `count > 1` or `per_member`, keeping unbatched hashes intact.
    #[inline]
    fn hash_if_batched<H: Hasher>(self, h: &mut H) {
        if Self::SUPPORTED && self.is_batched() {
            self.hash(h);
        }
    }
}

/// [`Small`]'s batch record: always 1 and not per-member, occupying zero bytes.
impl TriggerBatch for () {
    const SUPPORTED: bool = false;
    const ONE: Self = ();

    #[inline]
    fn count(self) -> u64 {
        1
    }

    #[inline]
    fn per_member(self) -> bool {
        false
    }

    #[inline]
    fn of(count: u64, per_member: bool) -> Option<Self> {
        (count == 1 && !per_member).then_some(())
    }
}

/// [`crate::Large`]'s batch record: a non-zero count capped at [`MAX_MULTIPLICITY`] and
/// whether the trigger fires per member of a stacked source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Batch {
    pub count: NonZeroU64,
    pub per_member: bool,
}

impl Default for Batch {
    #[inline]
    fn default() -> Self {
        Self::ONE
    }
}

impl TriggerBatch for Batch {
    const SUPPORTED: bool = true;
    const ONE: Self = Batch {
        count: NonZeroU64::MIN,
        per_member: false,
    };

    #[inline]
    fn count(self) -> u64 {
        self.count.get()
    }

    #[inline]
    fn per_member(self) -> bool {
        self.per_member
    }

    #[inline]
    fn of(count: u64, per_member: bool) -> Option<Self> {
        NonZeroU64::new(count.min(MAX_MULTIPLICITY)).map(|count| Batch { count, per_member })
    }
}

const _: () = {
    assert!(size_of::<<Small as Layout>::Multiplicity>() == 0);
    assert!(size_of::<<Small as Layout>::StackedMask>() == 0);
    assert!(size_of::<<Small as Layout>::Batch>() == 0);
};

mod coalesce;
mod each_token;
mod shares;
pub use shares::Places;
mod split;
pub use coalesce::TokenMerge;
pub use each_token::EachToken;

impl<L: Layout> State<L> {
    /// Whether any slot in this state represents more than one identical token.
    #[inline]
    pub fn has_stacks(&self) -> bool {
        !self.stacked.is_empty()
    }

    /// How many identical tokens the object in `slot` represents (1 for any ordinary object).
    #[inline]
    pub fn multiplicity(&self, slot: L::Slot) -> u64 {
        self.object(slot).multiplicity.get()
    }

    /// Creates a token stack of `count` identical tokens in `slot` (still in [`Zone::Nowhere`],
    /// ready to be moved to the battlefield with [`State::move_object`]).
    ///
    /// Returns [`Full`] if `count == 0`, if `count > 1` in [`Small`], or if [`State::make_token`]
    /// fails.
    pub fn make_token_stack(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        owner: Seat,
        what: Copiable<L>,
        count: u64,
    ) -> Result<(), Full> {
        let mult = L::Multiplicity::of(count).ok_or(Full::here())?;
        self.make_token(t, slot, owner, what)?;
        self.object_mut(slot).multiplicity = mult;
        if mult.get() > 1 {
            self.stacked.insert(slot);
        }
        Ok(())
    }

    /// Resets `slot`'s stack multiplicity to 1 and removes it from [`State::stacked`]
    /// when moving to a zone other than the battlefield.
    #[inline]
    pub(crate) fn clear_stack_if_off_battlefield(&mut self, slot: L::Slot, to: Zone) {
        if L::Multiplicity::SUPPORTED && to != Zone::Battlefield {
            self.object_mut(slot).multiplicity = L::Multiplicity::ONE;
            self.stacked.remove(slot);
        }
    }

    /// Queues a waiting trigger in a batch-capable layout, coalescing it into an existing
    /// identical `PendingTrigger` by saturating-adding their batch counts (capped at
    /// [`MAX_MULTIPLICITY`]) so large trigger piles do not overflow `State::triggers`.
    ///
    /// When `merge_alike_tokens` is `true`, triggers of the same non-self-mutating ability from
    /// distinct battlefield token slots with identical [`Copiable`] values also coalesce so
    /// repeated token doubling (such as Scute Swarm across 20 landfalls) stays O(1) in triggers
    /// per event.
    pub fn queue_trigger_coalescing(
        &mut self,
        trigger: PendingTrigger<L>,
        merge_alike_tokens: bool,
    ) -> Result<(), Full> {
        if !L::Batch::SUPPORTED {
            return self.queue_trigger(trigger);
        }
        if self.controller_left(&trigger) {
            return Ok(());
        }
        let trigger_token_sig = if merge_alike_tokens && !self.flags.derived_dirty {
            trigger.of.source.and_then(|src| {
                (self.is_current(src)
                    && self.object(src.slot).is_token()
                    && self.object(src.slot).on_battlefield())
                .then(|| (self.signature(src.slot), self.words_of(src.slot)))
            })
        } else {
            None
        };
        let len = self.triggers.len();
        for i in 0..len {
            let existing = self.triggers.as_slice()[i];
            let exact = existing.of == trigger.of
                && existing.info == trigger.info
                && existing.words == trigger.words
                && existing.batch.per_member() == trigger.batch.per_member();
            let alike_token = !exact
                && trigger_token_sig.is_some()
                && (
                    existing.of.card,
                    existing.of.face,
                    existing.of.ability,
                    existing.of.controller,
                    existing.info,
                    existing.words,
                ) == (
                    trigger.of.card,
                    trigger.of.face,
                    trigger.of.ability,
                    trigger.of.controller,
                    trigger.info,
                    trigger.words,
                )
                && existing.of.source.is_some_and(|src| {
                    self.is_current(src)
                        && self.object(src.slot).is_token()
                        && self.object(src.slot).on_battlefield()
                        && Some((self.signature(src.slot), self.words_of(src.slot)))
                            == trigger_token_sig
                });
            // The abilities that triggered as `existing` did are not about `trigger`.
            if (exact || alike_token)
                && PendingTrigger::hearing(self.triggers.as_slice(), i).is_empty()
            {
                let sum = existing.batch.count().saturating_add(trigger.batch.count());
                let per_member = existing.batch.per_member() || trigger.batch.per_member();
                self.triggers.as_mut_slice()[i].batch = L::Batch::of(sum, per_member)
                    .expect("coalesced trigger batch count is non-zero");
                return Ok(());
            }
        }
        self.triggers.push(trigger)
    }

    /// Default coalescing path called by [`State::queue_trigger`] in batch-capable layouts.
    pub(crate) fn queue_trigger_batched(&mut self, trigger: PendingTrigger<L>) -> Result<(), Full> {
        self.queue_trigger_coalescing(trigger, false)
    }

    /// Peels 1 copy off the waiting trigger at `index` when its batch count is greater than 1,
    /// leaving `count - 1` waiting, or removes and returns the trigger when `count == 1`.
    pub fn peel_trigger(&mut self, index: usize) -> PendingTrigger<L> {
        if L::Batch::SUPPORTED {
            let entry = &mut self.triggers.as_mut_slice()[index];
            let count = entry.batch.count();
            if count > 1 {
                let per_member = entry.batch.per_member();
                entry.batch =
                    L::Batch::of(count - 1, per_member).expect("remaining trigger count >= 1");
                return PendingTrigger {
                    batch: L::Batch::of(1, per_member).expect("peeled trigger count == 1"),
                    ..*entry
                };
            }
        }
        self.triggers.remove(index)
    }

    /// Peels 1 copy off a batched [`StackEntry`] at `place` (`batch.count() > 1`), inserting the
    /// peeled single copy immediately above it at `place + 1` and repairing ability-target indices
    /// on every entry. Returns the stack position of the single copy (`place + 1` if peeled,
    /// or `place` unchanged if `count == 1` or in `Small`).
    pub fn peel_stack_entry(&mut self, place: usize) -> Result<usize, Full> {
        let several = L::Batch::SUPPORTED
            && (self.stack.as_slice().get(place)).is_some_and(|entry| entry.batch.count() > 1);
        if !several {
            return Ok(place);
        }
        self.part_stack_entry(place, 1)
    }

    /// Sets `take` of the copies that the entry at `place` stands for apart, as an entry right above
    /// the rest, and returns the position of those taken. With all the copies taken nothing changes.
    ///
    /// # Panics
    ///
    /// Panics if there is no such entry, or if it stands for fewer copies.
    pub fn part_stack_entry(&mut self, place: usize, take: u64) -> Result<usize, Full> {
        let entry = self.stack.as_slice()[place].clone();
        let (count, per_member) = (entry.batch.count(), entry.batch.per_member());
        assert!(take >= 1 && take <= count, "no {take} copies of {count}");
        if take == count {
            return Ok(place);
        }
        let of = |count| L::Batch::of(count, per_member).expect("a part of a batch");
        let insert_at = place + 1;
        let peeled = StackEntry {
            batch: of(take),
            ..entry
        };
        self.stack.insert(insert_at, peeled)?;
        self.stack.as_mut_slice()[place].batch = of(count - take);
        let shift = |target: &mut Target<L>| {
            if let Some(AbilityTarget::At(p)) = target.as_ability()
                && p >= insert_at
            {
                *target = Target::ability(target.spec(), p + 1);
            }
        };
        // Any entry may name an ability above it once an effect changed its target.
        for other in self.stack.as_mut_slice() {
            for target in other.targets.as_mut_slice() {
                shift(target);
            }
        }
        for row in self.stack_damage.as_mut_slice() {
            if row.position >= insert_at {
                row.position += 1;
            }
        }
        for row in self.departed_spells.as_mut_slice() {
            for target in row.entry.targets.as_mut_slice() {
                shift(target);
            }
        }
        self.repair_stack_entries(insert_at, true);
        Ok(insert_at)
    }

    /// Decrements a batched ability's count at `place` by 1 without removing the entry, returning
    /// `true` if `place` held a non-spell entry with `batch.count() > 1`.
    pub fn decrement_stack_batch(&mut self, place: usize) -> bool {
        if !L::Batch::SUPPORTED {
            return false;
        }
        let Some(entry) = self.stack.as_mut_slice().get_mut(place) else {
            return false;
        };
        let count = entry.batch.count();
        if entry.spell().is_some() || count <= 1 {
            return false;
        }
        let per_member = entry.batch.per_member();
        entry.batch =
            L::Batch::of(count - 1, per_member).expect("remaining stack batch count >= 1");
        true
    }

    /// Has the triggered ability at `place` on the stack come from `source`, or be about `object`,
    /// where one is given: a token that has just left the stack of tokens that the ability named.
    ///
    /// # Panics
    ///
    /// Panics if there is no entry at `place`.
    pub fn name_token_at(
        &mut self,
        place: usize,
        source: Option<ObjectRef<L>>,
        object: Option<ObjectRef<L>>,
    ) {
        if let StackItem::Triggered { of, info } = &mut self.stack.as_mut_slice()[place].item {
            of.source = source.or(of.source);
            info.object = object.or(info.object);
        }
    }

    /// Updates the top stack entry's batch count (preserving `per_member`), used when a batched
    /// resolution short-circuits after resolving a prefix of copies.
    pub fn set_top_batch_count(&mut self, count: u64) {
        if L::Batch::SUPPORTED
            && let Some(top) = self.stack.as_mut_slice().last_mut()
        {
            let per_member = top.batch.per_member();
            top.batch = L::Batch::of(count, per_member).expect("updated stack batch count >= 1");
        }
    }

    /// Stack position of the spell entry whose object occupies `slot`, if any.
    pub fn spell_stack_position(&self, slot: L::Slot) -> Option<usize> {
        self.stack
            .iter()
            .position(|entry| entry.spell().is_some_and(|r| r.slot == slot))
    }

    /// Peels 1 copy off a batched spell [`StackEntry`] at `place` (`batch.count() > 1`),
    /// inserting the peeled single copy bound to `new_object` immediately above it at `place + 1`
    /// and repairing ability-target indices and damage-share positions above it.
    pub fn peel_spell_stack_entry(
        &mut self,
        place: usize,
        new_object: ObjectRef<L>,
        shares: Shares<L>,
    ) -> Result<usize, Full> {
        if !L::Batch::SUPPORTED {
            return Ok(place);
        }
        let Some(mut entry) = self.stack.as_slice().get(place).cloned() else {
            return Ok(place);
        };
        let count = entry.batch.count();
        if count <= 1 {
            return Ok(place);
        }
        let StackItem::Spell { ref mut object, .. } = entry.item else {
            return Ok(place);
        };
        *object = new_object;
        let per_member = entry.batch.per_member();
        let insert_at = place + 1;
        let peeled = StackEntry {
            batch: L::Batch::of(1, per_member).expect("peeled spell stack entry count == 1"),
            ..entry
        };
        self.stack.insert(insert_at, peeled)?;
        self.stack.as_mut_slice()[place].batch =
            L::Batch::of(count - 1, per_member).expect("remaining spell batch count >= 1");
        let shift = |target: &mut Target<L>| {
            if let Some(AbilityTarget::At(p)) = target.as_ability()
                && p >= insert_at
            {
                *target = Target::ability(target.spec(), p + 1);
            }
        };
        for above in &mut self.stack.as_mut_slice()[insert_at + 1..] {
            for target in above.targets.as_mut_slice() {
                shift(target);
            }
        }
        for row in self.stack_damage.as_mut_slice() {
            if row.position >= insert_at {
                row.position += 1;
            }
        }
        if !shares.is_empty() {
            let at = self
                .stack_damage
                .as_slice()
                .partition_point(|row| row.position < insert_at);
            self.stack_damage.insert(
                at,
                StackShares {
                    position: insert_at,
                    shares,
                },
            )?;
        }
        for row in self.departed_spells.as_mut_slice() {
            for target in row.entry.targets.as_mut_slice() {
                shift(target);
            }
        }
        self.repair_stack_entries(insert_at, true);
        Ok(insert_at)
    }

    /// Peels 1 copy off the top batched stack entry (`batch.count() > 1`) for per-copy fallback
    /// resolution, leaving `count - 1` on top of the stack and preserving any announced damage
    /// shares on the top entry.
    pub fn peel_top_resolving_entry(&mut self) -> (StackEntry<L>, Shares<L>) {
        let top_idx = self.stack.len() - 1;
        let shares = self.stack_shares(top_idx);
        let top = self
            .stack
            .as_mut_slice()
            .last_mut()
            .expect("a batched stack entry to peel");
        let count = top.batch.count();
        debug_assert!(count > 1);
        let per_member = top.batch.per_member();
        top.batch = L::Batch::of(count - 1, per_member).expect("remaining stack batch count >= 1");
        let peeled = StackEntry {
            batch: L::Batch::of(1, per_member).expect("peeled stack entry count == 1"),
            ..top.clone()
        };
        (peeled, shares)
    }
}

#[cfg(test)]
mod tests;
