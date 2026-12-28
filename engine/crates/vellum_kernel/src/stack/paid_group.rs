//! Several permanents that the cost of an activated ability tapped, kept for its effect to read
//! each of them ([`vellum_card::Ability::reads_each_tapped`]).
//!
//! Implements: none. Stores them for the rules that pay costs and resolve abilities.
//!
//! The first is the one object that a stack entry keeps ([`StackEntry::paid`]). All of them are a
//! carried group of their own ([`State::carry`]), and the entry keeps the number of that group in
//! the place of its X, which the card table allows only of an ability with no other use for it.
//! Each activation has its own group, and the copies of an ability share the original's.

use vellum_card::Ability;

use super::carried::Cargo;
use super::{CarriedObject, StackEntry, StackItem, TriggerInfo};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::{Layout, Number, Queue as _, UnsignedNumber as _, index};
use crate::object::ObjectRef;
use crate::state::State;

impl<L: Layout> StackEntry<L> {
    /// The handle of the group of permanents that the ability's cost tapped, if it is one that
    /// keeps a group. An ability that keeps one object and an X of its own gives a handle too, of
    /// a group that is not its own, so only [`StackEntry::paid_info`] reads the group. For the
    /// store of groups a handle too many only keeps a group until that ability has resolved.
    pub(super) fn paid_group(&self) -> Option<L::Index> {
        let StackItem::Activated { paid: Some(_), .. } = self.item else {
            return None;
        };
        // Numbered from 1, past the seats: the handles of a layout with more seats start later.
        let number = self.x.to_usize().checked_sub(1)?;
        let group = index::<L>(L::Slot::PLAYERS.checked_add(number)?);
        let info = TriggerInfo::<L> {
            subject: group,
            ..TriggerInfo::default()
        };
        info.carries_group().then_some(group)
    }

    /// What the cost of `ability`, the one this entry is of, took, as what a trigger is about is
    /// told: the one object, or the first of the group that [`State::each_carried`] gives.
    pub fn paid_info(&self, ability: &Ability) -> TriggerInfo<L> {
        let mut info = TriggerInfo {
            object: self.paid(),
            ..TriggerInfo::default()
        };
        if let Some(group) = self.paid_group()
            && ability.reads_each_tapped()
        {
            info.subject = group;
        }
        info
    }
}

impl<L: Layout> State<L> {
    /// Records `tapped`, all the permanents that the cost of the ability being activated, the top
    /// of the stack, is about to tap, for an effect that reads each of them (see CR 608.2k). Each
    /// is marked as an entrant with no X is ([`State::carry_entrants`]), so its last known
    /// information is kept from the moment it leaves the battlefield (see CR 608.2h).
    ///
    /// # Errors
    ///
    /// [`Full`] if there is no room for the group.
    #[cold]
    #[inline(never)]
    pub fn record_paid_group(&mut self, tapped: Bitboard<L::Slot>) -> Result<(), Full> {
        let Some(first) = tapped.iter().next() else {
            return Ok(());
        };
        let group = self.free_group()?;
        for slot in tapped.iter() {
            self.carried_objects.push(CarriedObject {
                group,
                entrant: L::Count::ONE,
                what: Cargo::Object(self.object_ref(slot)),
                ..CarriedObject::default()
            })?;
        }
        let number = Into::<usize>::into(group) - L::Slot::PLAYERS + 1;
        let number = u64::try_from(number).ok().and_then(L::Count::try_from_u64);
        self.announce_x(number.ok_or(Full::here())?);
        self.record_paid_object(self.object_ref(first));
        Ok(())
    }

    /// Every object the ability with `info` carries, or the one object it is about, whether or not
    /// it is still where it was.
    pub fn each_carried(&self, info: TriggerInfo<L>) -> impl Iterator<Item = ObjectRef<L>> {
        let grouped = info.carries_group();
        let group = (self.carried_objects.iter())
            .filter(move |row| grouped && row.group == info.subject)
            .filter_map(CarriedObject::object);
        group.chain(info.object.filter(|_| !grouped))
    }
}
