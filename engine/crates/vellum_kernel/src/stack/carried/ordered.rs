//! A carried group whose first object the ability names apart from the others: "return that card to
//! the battlefield", and then "the other cards exiled this way"
//! ([`vellum_card::Objects::CarriedPart`]). The order of the rows says which is the first, so a row
//! holds nothing more for it.
//!
//! Implements: none. Stores the objects that delayed abilities carry.

use std::num::NonZeroU16;

use super::{Cargo, CarriedObject, DelayedTrigger, TriggerInfo};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{AbilityRef, ObjectRef, State, TriggeredAbility};

impl<L: Layout> State<L> {
    /// [`State::delay_trigger`] for an ability that names `first` apart from `others`, which it
    /// carries in a group after it. With no others it carries `first` alone, as any ability with one
    /// object does.
    ///
    /// # Errors
    ///
    /// If one of the stores of what waits has no room.
    #[cold]
    #[inline(never)]
    pub fn delay_trigger_in_order(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        amount: L::Count,
        (first, others): (L::Slot, Bitboard<L::Slot>),
        turn: Option<NonZeroU16>,
    ) -> Result<(), Full> {
        let others = others & !Bitboard::single(first);
        let mut info = TriggerInfo {
            amount,
            ..TriggerInfo::default()
        };
        if others.is_empty() {
            info.object = Some(self.object_ref(first));
            return self.delayed.push(DelayedTrigger { of, info, turn });
        }
        let group = self.free_group()?;
        info.subject = group;
        let result = (std::iter::once(first).chain(others.iter()))
            .try_for_each(|slot| {
                self.carried_objects.push(CarriedObject {
                    group,
                    what: Cargo::Object(self.object_ref(slot)),
                    ..CarriedObject::default()
                })
            })
            .and_then(|()| self.delayed.push(DelayedTrigger { of, info, turn }));
        if result.is_err() {
            self.forget_unnamed_carried_objects();
        }
        result
    }

    /// [`State::delay_trigger_in_order`] of `first` and then `other`, where either may have left since.
    /// The ability finds each only while it is that object, and `other` is never taken for the first.
    ///
    /// # Errors
    ///
    /// If one of the stores of what waits has no room.
    #[cold]
    #[inline(never)]
    pub fn delay_trigger_about_pair(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        amount: L::Count,
        pair: [ObjectRef<L>; 2],
        turn: Option<NonZeroU16>,
    ) -> Result<(), Full> {
        let group = self.free_group()?;
        let info = TriggerInfo {
            amount,
            subject: group,
            ..TriggerInfo::default()
        };
        let result = (pair.into_iter())
            .try_for_each(|object| {
                self.carried_objects.push(CarriedObject {
                    group,
                    what: Cargo::Object(object),
                    ..CarriedObject::default()
                })
            })
            .and_then(|()| self.delayed.push(DelayedTrigger { of, info, turn }));
        if result.is_err() {
            self.forget_unnamed_carried_objects();
        }
        result
    }

    /// The first object the trigger carries, while it is in the same zone and incarnation, with the
    /// cards that were one permanent with it as it was exiled. Nothing once it has moved on: no other
    /// object takes its place.
    #[cold]
    #[inline(never)]
    pub fn first_carried(&self, info: TriggerInfo<L>) -> Bitboard<L::Slot> {
        let first = if info.carries_group() {
            (self.carried_objects.iter())
                .find(|row| row.group == info.subject)
                .and_then(CarriedObject::object)
        } else {
            info.object
        };
        first
            .filter(|&object| self.is_current(object))
            .map_or(Bitboard::EMPTY, |object| self.exiled_together(object.slot))
    }
}
