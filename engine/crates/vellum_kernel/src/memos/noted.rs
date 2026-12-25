//! The creature types noted for a permanent
//! ([`vellum_card::ChoiceEffect::NoteUnnotedCreatureType`]).
//!
//! While the permanent exists, each type is a memo of it ([`Memo::NotedType`]). An ability of it
//! that notes a type may still be waiting or on the stack once it has left (see [CR 113.7a]):
//! "Once activated or triggered, an ability exists on the stack independently of its source." So
//! as the permanent leaves, those abilities carry the types noted so far in a group of their own
//! ([`crate::stack::TriggerInfo::carries_group`]), and one that resolves adds its type for the
//! others.
//!
//! Implements: none. Keeps the types in the memo store and with the abilities that need them.
//!
//! [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a

use super::{Kinds, Layout, Memo, State};
use crate::chosen::ANOTHER;
use crate::fixed::Full;
use crate::layout::Queue as _;
use crate::stack::{AbilityRef, StackItem, TriggerInfo, TriggeredAbility};
use crate::state::ObjectRef;
use crate::table::GameTable;

/// Whether the triggered ability `of` is one of `source`'s that notes a creature type for it.
fn notes<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    source: ObjectRef<L>,
) -> bool {
    of.source == Some(source)
        && (of.ability.of_face(t.def(of.card).face(of.face))).notes_creature_type()
}

impl<L: Layout> State<L> {
    /// Whether the creature type with this number ([`crate::SubtypeNumbers`]) has been noted for
    /// `source`, as its triggered ability with `info` asks when it resolves. [`ANOTHER`] stands
    /// for every type that no card of the game names. There are more of those than a permanent
    /// can note, so it is never used up.
    #[cold]
    #[inline(never)]
    pub fn has_noted_type(&self, source: ObjectRef<L>, info: TriggerInfo<L>, number: u8) -> bool {
        if self.is_current(source) {
            self.memos
                .find(Kinds::CHOSEN, source.slot, |memo| {
                    (memo == Memo::NotedType(number)).then_some(())
                })
                .is_some()
        } else {
            info.carries_group() && self.carries_creature_type(info.subject, number)
        }
    }

    /// Notes the creature type with this number for `source`. If it has left, its other
    /// abilities that are still to note a type carry this one. A type no card of the game names
    /// is not written down, as [`State::has_noted_type`] says.
    ///
    /// # Errors
    ///
    /// If the memo store, or the store of what abilities carry, has no room.
    #[cold]
    #[inline(never)]
    pub fn note_creature_type(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        number: u8,
    ) -> Result<(), Full> {
        if number == ANOTHER {
            return Ok(());
        }
        if self.is_current(source) {
            return self.remember(source.slot, Memo::NotedType(number));
        }
        self.carry_noted_types(t, source, &[number])
    }

    /// Has the waiting abilities of the permanent in `slot`, which is about to leave, carry the
    /// creature types noted for it.
    #[cold]
    #[inline(never)]
    pub(crate) fn keep_noted_types(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let mut noted: Vec<u8> = Vec::new();
        for memo in self.memos(slot).iter() {
            if let Memo::NotedType(number) = memo {
                noted.push(number);
            }
        }
        self.carry_noted_types(t, self.object_ref(slot), &noted)
    }

    /// Adds the types `numbers` to the group that every waiting ability of `source` that notes a
    /// type carries. With no such ability nothing is kept, since nothing will ask.
    fn carry_noted_types(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        numbers: &[u8],
    ) -> Result<(), Full> {
        let mut asks = false;
        let mut group = None;
        let waiting = (self.triggers.as_slice().iter().map(|tr| (&tr.of, &tr.info))).chain(
            (self.stack.as_slice().iter()).filter_map(|entry| match &entry.item {
                StackItem::Triggered { of, info } => Some((of, info)),
                StackItem::Spell { .. } | StackItem::Activated { .. } => None,
            }),
        );
        for (of, info) in waiting {
            if notes(t, of, source) {
                asks = true;
                group = group.or(info.carries_group().then_some(info.subject));
            }
        }
        if !asks || numbers.is_empty() {
            return Ok(());
        }
        let group = match group {
            Some(group) => group,
            None => self.free_group()?,
        };
        for &number in numbers {
            self.carry_creature_type(group, number)?;
        }
        for tr in self.triggers.as_mut_slice() {
            if notes(t, &tr.of, source) {
                tr.info.subject = group;
            }
        }
        for entry in self.stack.as_mut_slice() {
            if let StackItem::Triggered { of, info } = &mut entry.item
                && notes(t, of, source)
            {
                info.subject = group;
            }
        }
        Ok(())
    }
}
