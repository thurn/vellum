//! The permanents that the spell an ability triggered on targets, which the ability carries.
//!
//! Implements: none. Stores the objects that triggered abilities carry.

use super::{Cargo, CarriedObject};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::stack::TriggerInfo;
use crate::state::State;

impl<L: Layout> State<L> {
    /// `info`, whose object is the spell its ability triggered on, naming `targets` too, the
    /// permanents that spell targets, as a group of their own even when there is one. The group
    /// follows a change of those targets ([`State::carry_new_targets`]).
    #[cold]
    #[inline(never)]
    pub fn carry_targets(
        &mut self,
        mut info: TriggerInfo<L>,
        targets: Bitboard<L::Slot>,
    ) -> Result<TriggerInfo<L>, Full> {
        if targets.is_empty() {
            return Ok(info);
        }
        info.subject = self.free_group()?;
        self.carry_new_targets(info, targets)?;
        Ok(info)
    }

    /// Has the group that `info` names ([`State::carry_targets`]) hold `targets`, what its spell
    /// targets now, and nothing else. With none it holds the spell itself, which is no permanent, so
    /// that the group keeps its handle.
    #[cold]
    #[inline(never)]
    pub fn carry_new_targets(
        &mut self,
        info: TriggerInfo<L>,
        targets: Bitboard<L::Slot>,
    ) -> Result<(), Full> {
        let group = info.subject;
        self.carried_objects.retain(|row| row.group != group);
        let row = |object| CarriedObject {
            group,
            what: Cargo::Object(object),
            ..CarriedObject::default()
        };
        if targets.is_empty()
            && let Some(spell) = info.object
        {
            return self.carried_objects.push(row(spell));
        }
        for slot in targets.iter() {
            self.carried_objects.push(row(self.object_ref(slot)))?;
        }
        Ok(())
    }
}
