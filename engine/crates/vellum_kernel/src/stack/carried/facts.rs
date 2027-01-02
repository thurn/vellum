//! Fact-carrying and maintenance helpers for carried trigger groups.
//!
//! Implements: none. Stores facts carried by triggered abilities and maintains carried groups.

use vellum_card::CounterKind;

use super::{CARRIED_OBJECTS, Cargo, CarriedObject, Fact, TriggerInfo, stack_ref, subject_in};
use crate::bitboard::Bitboard;
use crate::counters::StoredKind;
use crate::fit::{Misfit, room};
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::{Layout, Number as _, Queue, UnsignedNumber as _, index};
use crate::stack::StackItem;
use crate::stacks::TokenMultiplicity;
use crate::state::{ObjectRef, State};

impl<L: Layout> State<L> {
    /// `info`, of a "one or more counters are put on" ability, naming `kind` too, a kind of counter
    /// its event put. The first makes a group of its own, and a kind the group has already is not
    /// added again, so "one of each of those kinds" is one counter for each row.
    #[cold]
    #[inline(never)]
    pub fn carry_counter_kind(
        &mut self,
        mut info: TriggerInfo<L>,
        kind: CounterKind,
    ) -> Result<TriggerInfo<L>, Full> {
        if !info.carries_group() {
            info.subject = self.free_group()?;
        } else if self.carries_counter_kind(info, kind) {
            return Ok(info);
        }
        self.carried_objects.push(CarriedObject {
            group: info.subject,
            what: Cargo::Fact(Fact::CounterKind(StoredKind::new(kind)?)),
            ..CarriedObject::default()
        })?;
        Ok(info)
    }

    /// Whether the ability with `info` carries `kind` ([`State::carry_counter_kind`]).
    pub fn carries_counter_kind(&self, info: TriggerInfo<L>, kind: CounterKind) -> bool {
        (self.carried_objects.iter()).any(|row| row.group == info.subject && row.is_of_kind(kind))
    }

    /// `info`, of a "one or more counters are put on" ability that puts the same number and kind
    /// of counters, adding `count` of `kind` to what it carries. Reuses [`CarriedObject::entrant`]
    /// to store the count without growing the row.
    #[cold]
    #[inline(never)]
    pub fn carry_counter_kind_count(
        &mut self,
        mut info: TriggerInfo<L>,
        kind: CounterKind,
        count: L::Count,
    ) -> Result<TriggerInfo<L>, Full> {
        if !info.carries_group() {
            info.subject = self.free_group()?;
        } else if let Some(row) = (self.carried_objects.as_mut_slice().iter_mut())
            .find(|row| row.group == info.subject && row.is_of_kind(kind))
        {
            row.entrant = row.entrant.checked_add(count).ok_or(Full::here())?;
            return Ok(info);
        }
        self.carried_objects.push(CarriedObject {
            group: info.subject,
            entrant: count,
            what: Cargo::Fact(Fact::CounterKind(StoredKind::new(kind)?)),
            ..CarriedObject::default()
        })?;
        Ok(info)
    }

    /// How many counters of `kind` the ability with `info` carries
    /// ([`State::carry_counter_kind_count`]), or zero if it carries none of that kind.
    pub fn carried_counter_kind_count(&self, info: TriggerInfo<L>, kind: CounterKind) -> L::Count {
        (self.carried_objects.iter())
            .find(|row| row.group == info.subject && row.is_of_kind(kind))
            .map_or(L::Count::ZERO, |row| row.entrant)
    }

    /// Has `group` hold the creature type with this number, once however often it is added.
    pub(crate) fn carry_creature_type(&mut self, group: L::Index, number: u8) -> Result<(), Full> {
        if self.carries_creature_type(group, number) {
            return Ok(());
        }
        self.carried_objects.push(CarriedObject {
            group,
            what: Cargo::Fact(Fact::CreatureType(number)),
            ..CarriedObject::default()
        })
    }

    /// Whether `group` holds the creature type with this number.
    pub(crate) fn carries_creature_type(&self, group: L::Index, number: u8) -> bool {
        (self.carried_objects.iter())
            .any(|row| row.group == group && row.what == Cargo::Fact(Fact::CreatureType(number)))
    }

    /// All pending copies of a trigger share the last note for the same departed source.
    /// Zigzag encoding gives the same unsigned value in both layouts. Every signed
    /// 16-bit life total fits in the two available bytes in a small game.
    pub(crate) fn carry_life(&mut self, group: L::Index, life: L::Life) -> Result<(), Full> {
        let n = life.to_i64();
        let bits = ((n << 1) ^ (n >> 63)).cast_unsigned();
        let note = CarriedObject {
            group,
            what: Cargo::Fact(Fact::NotedLife(bits.to_le_bytes()[0])),
            entrant: L::Count::try_from_u64(bits >> 8).ok_or_else(Full::here)?,
            ..CarriedObject::default()
        };
        for row in self.carried_objects.as_mut_slice() {
            if row.group == group && matches!(row.what, Cargo::Fact(Fact::NotedLife(_))) {
                *row = note;
                return Ok(());
            }
        }
        self.carried_objects.push(note)
    }

    /// The last note carried by an ability of a permanent that has left.
    pub fn carried_life(&self, info: TriggerInfo<L>) -> Option<L::Life> {
        if !info.carries_group() {
            return None;
        }
        self.carried_objects.iter().find_map(|row| match row.what {
            Cargo::Fact(Fact::NotedLife(low)) if row.group == info.subject => {
                let bits = (row.entrant.to_u64() << 8) | u64::from(low);
                let life = (bits >> 1).cast_signed() ^ -i64::from(low & 1);
                L::Life::try_from_i64(life)
            }
            Cargo::Object(_) | Cargo::Fact(_) => None,
        })
    }

    /// The handle of a group that no row uses.
    pub(crate) fn free_group(&self) -> Result<L::Index, Full> {
        (L::Slot::PLAYERS..stack_ref::<L>())
            .map(index::<L>)
            .find(|&group| !self.carried_objects.iter().any(|row| row.group == group))
            .ok_or(Full::here())
    }

    /// Has each group that holds the token stack `from` hold `to` too, tokens that have just
    /// left that stack for one of their own.
    #[cold]
    #[inline(never)]
    pub(crate) fn carry_split(&mut self, from: L::Slot, to: L::Slot) -> Result<(), Full> {
        let (from, to) = (self.object_ref(from), self.object_ref(to));
        for i in 0..self.carried_objects.len() {
            let row = self.carried_objects.as_slice()[i];
            if row.object() == Some(from) {
                self.carried_objects.push(CarriedObject {
                    what: Cargo::Object(to),
                    ..row
                })?;
            }
        }
        Ok(())
    }

    /// The objects the trigger carries that are still in the same zone and incarnation.
    #[cold]
    #[inline(never)]
    pub fn carried_group(&self, info: TriggerInfo<L>) -> Bitboard<L::Slot> {
        let group = self
            .carried_objects
            .iter()
            .filter(|row| row.group == info.subject)
            .filter_map(CarriedObject::object);
        self.all_exiled_together(self.current_slots(group).collect())
    }

    /// Whether `object` is what one of the objects the ability with `info` carries became in its
    /// next zone move, as a card in exile becomes the spell or the land it is played as (see
    /// [CR 400.7i], and see [CR 400.7h]): "other parts of that effect can find the new object that
    /// card becomes after it moves to the stack as a result of being cast this way." The move
    /// gave it the next incarnation ([`State::moved_ref`]).
    ///
    /// [CR 400.7h]: https://yawgatog.com/resources/magic-rules/#R4007h
    /// [CR 400.7i]: https://yawgatog.com/resources/magic-rules/#R4007i
    #[cold]
    #[inline(never)]
    pub fn carries_as_moved(&self, info: TriggerInfo<L>, object: ObjectRef<L>) -> bool {
        let became = |carried: ObjectRef<L>| {
            carried.slot == object.slot && carried.incarnation.wrapping_add(1) == object.incarnation
        };
        if info.carries_group() {
            (self.carried_objects.iter())
                .any(|row| row.group == info.subject && row.object().is_some_and(became))
        } else {
            info.object.is_some_and(became)
        }
    }

    /// Has the delayed ability at `index` of [`State::delayed`] no longer wait for `object`, one it
    /// carries, and removes the ability if it carries nothing else. Says whether it was removed.
    #[cold]
    #[inline(never)]
    pub fn stop_waiting_for(&mut self, index: usize, object: ObjectRef<L>) -> bool {
        let info = self.delayed.as_slice()[index].info;
        let done = if info.carries_group() {
            self.carried_objects
                .retain(|row| row.group != info.subject || row.object() != Some(object));
            !(self.carried_objects.iter()).any(|row| row.group == info.subject)
        } else {
            info.object == Some(object)
        };
        if done {
            self.delayed.remove(index);
        }
        done
    }

    /// Discards groups whose abilities are gone. Called at priority, after resolution, so
    /// the groups of popped entries are kept while those entries are still resolving, and as an
    /// ability that carries its attackers fails its intervening "if" while nothing resolves.
    #[cold]
    #[inline(never)]
    pub fn forget_unnamed_carried_objects(&mut self) {
        self.carried_objects.retain(|row| {
            let refers = |info: &TriggerInfo<L>| info.subject == row.group;
            self.delayed
                .iter()
                .map(|tr| &tr.info)
                .chain(self.triggers.iter().map(|tr| &tr.info))
                .any(refers)
                || (self.stack.iter()).any(|entry| entry.info().is_some_and(refers))
                // A copy of a countered ability names what the original tapped (see CR 707.10).
                || (self.stack.iter())
                    .chain(self.departed_spells.iter().map(|row| &row.entry))
                    .any(|entry| entry.paid_group() == Some(row.group))
        });
    }

    /// Repairs the stack places that triggered abilities name ([`TriggerInfo::stack_entry`])
    /// after the entry at `place` left the stack, or, with `inserted`, after one was inserted
    /// there. Only triggers on the stack above it and those waiting for it can name it.
    pub fn repair_stack_entries(&mut self, place: usize, inserted: bool) {
        let repair = |info: &mut TriggerInfo<L>| {
            if info.stack_entry().is_some() {
                *info = if inserted {
                    info.after_insertion(place)
                } else {
                    info.after_removal(place)
                };
            }
        };
        let from = if inserted { place + 1 } else { place };
        for entry in self.stack.as_mut_slice().iter_mut().skip(from) {
            if let StackItem::Triggered { info, .. } = &mut entry.item {
                repair(info);
            }
        }
        for waiting in self.triggers.as_mut_slice() {
            repair(&mut waiting.info);
        }
    }

    /// Like [`Self::repair_stack_entries`] for a removal at `place` of an ability kept in row
    /// `row` of [`State::departed_spells`]: triggers that name that ability and carry its source
    /// record `row` instead of clearing to zero, so two countered abilities of one permanent
    /// remain distinct.
    pub(crate) fn repair_removed_ability(&mut self, place: usize, row: usize) {
        let repair = |info: &mut TriggerInfo<L>| {
            if info.object.is_some()
                && info.stack_entry() == Some(crate::state::AbilityTarget::At(place))
            {
                *info = info.with_departed_row(row);
            } else if info.stack_entry().is_some() {
                *info = info.after_removal(place);
            }
        };
        for entry in self.stack.as_mut_slice().iter_mut().skip(place) {
            if let StackItem::Triggered { info, .. } = &mut entry.item {
                repair(info);
            }
        }
        for waiting in self.triggers.as_mut_slice() {
            repair(&mut waiting.info);
        }
    }

    pub(crate) fn carried_objects_fit<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "the objects carried by delayed abilities",
            self.carried_objects.len(),
            <M::Queue<CarriedObject<M>, CARRIED_OBJECTS> as Queue<CarriedObject<M>>>::CAPACITY,
        )?;
        for row in self.carried_objects.iter() {
            if M::Multiplicity::of(row.left.get()).is_none() {
                return Err(Misfit::TokenStack);
            }
            Self::entrant_fits::<M>(row)?;
            if let Cargo::Fact(Fact::CounterKind(kind)) = row.what {
                kind.fits::<M>()?;
            }
            let group = subject_in::<L, M>(row.group.into());
            if group >= stack_ref::<M>() {
                return Err(Misfit::IndexTooWide { index: group });
            }
            if let Some(object) = row.object()
                && object.slot.to::<M::Slot>().is_none()
            {
                return Err(Misfit::PoolTooSmall {
                    slots: M::Slot::COUNT - M::Slot::POOL,
                });
            }
        }
        Ok(())
    }
}

impl<L: Layout> TriggerInfo<L> {
    /// The largest stack-place code (`place + 1`) before the range reserved for rows of
    /// [`State::departed_spells`](crate::State::departed_spells), which count down from
    /// [`Self::unplaced`]: 127 in [`crate::Small`] (stack capacity is 64).
    #[inline]
    pub(super) fn departed_limit() -> usize {
        Self::unplaced().to_usize() / 2
    }

    /// Records that the ability this trigger names was kept in row `row` of
    /// [`State::departed_spells`](crate::State::departed_spells).
    #[inline]
    #[must_use]
    pub fn with_departed_row(mut self, row: usize) -> Self {
        debug_assert!(self.stack_entry().is_some());
        let code = Self::unplaced().to_usize() - 1 - row;
        debug_assert!(code > Self::departed_limit());
        self.amount = L::Count::saturating_from_usize(code);
        self
    }

    /// The row of [`State::departed_spells`](crate::State::departed_spells) holding the ability
    /// this trigger names, if it left the stack and was kept there.
    #[inline]
    pub fn departed_row(self) -> Option<usize> {
        if !(stack_ref::<L>()..super::replicated::<L>()).contains(&self.subject.into()) {
            return None;
        }
        if self.amount == Self::unplaced() {
            return None;
        }
        let n = self.amount.to_usize();
        (n > Self::departed_limit()).then(|| Self::unplaced().to_usize() - 1 - n)
    }
}
