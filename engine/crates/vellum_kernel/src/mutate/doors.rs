//! The doors of a Room: which of its halves a permanent has unlocked (see CR 709.5c). The face
//! up says it ([`vellum_card::definition::Shape::Room`]), so a Room keeps no other state while
//! it is no copy. Under a copy effect the designations stay the permanent's own (see [CR 709.5b]):
//! "The existence of each half of an object with a shared type line is part of that object’s
//! copiable values", and which are unlocked is not. The copy effect's face and
//! [`Memo::Doors`] hold them then.
//!
//! Implements: none. Changes the face of a Room as the rules say.
//!
//! [CR 709.5b]: https://yawgatog.com/resources/magic-rules/#R7095b

use vellum_card::definition::Shape;
use vellum_card::{AbilityIx, Door, FaceIx};

use crate::event::{DoorChange, Event};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::memos::Memo;
use crate::object::Flag;
use crate::query::Copiable;
use crate::reference::Permanent;
use crate::stack::{StackItem, TriggeredAbility};
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> Copiable<L> {
    /// These values as a new permanent has them that copies them. One that copies a Room enters
    /// with neither door unlocked, since nothing cast a half of it (see [CR 709.5d]): "If it’s
    /// entering the battlefield and neither half was cast as a spell, it enters with neither
    /// unlocked designation."
    ///
    /// [CR 709.5d]: https://yawgatog.com/resources/magic-rules/#R7095d
    #[inline]
    #[must_use]
    pub fn as_entering(self, t: &GameTable) -> Copiable<L> {
        if t.can(Capability::Rooms) && self.is_room(t) {
            self.turned(t, FaceIx::LOCKED)
        } else {
            self
        }
    }

    /// Whether these are the values of a Room that is not face down.
    fn is_room(self, t: &GameTable) -> bool {
        self.shape(t) == Shape::Room && !self.face_up().is_face_down()
    }
}

/// Where an ability of a Room is in the abilities of the face `to`, which was at `index` of those
/// of the face `from`: with both doors unlocked, the abilities of the left half, `left` of them,
/// come before those of the right. None for an ability of a door that is locked now.
fn moved(index: u8, from: FaceIx, to: FaceIx, left: u8) -> Option<u8> {
    let (door, place) = match from {
        FaceIx::FRONT => (Door::Left, index),
        FaceIx::BACK => (Door::Right, index),
        FaceIx::FUSED if index < left => (Door::Left, index),
        FaceIx::FUSED => (Door::Right, index - left),
        _ => return None,
    };
    if !door.is_unlocked(to) {
        return None;
    }
    Some(match (door, to) {
        (Door::Right, FaceIx::FUSED) => place + left,
        _ => place,
    })
}

impl<L: Layout> State<L> {
    /// The face up of the Room in `slot`, which says which of its doors are unlocked; none for an
    /// object that is no Room on the battlefield, or is face down.
    #[inline]
    pub fn room_face(&self, t: &GameTable, slot: L::Slot) -> Option<FaceIx> {
        if !t.can(Capability::Rooms) {
            return None;
        }
        let o = self.object(slot);
        (o.on_battlefield() && t.def(o.card).shape == Shape::Room && !o.face.is_face_down())
            .then_some(o.face)
    }

    /// The values `values` as the permanent in `slot` has them once it becomes a copy of them: of
    /// a Room, with the doors unlocked that the permanent has unlocked itself, so none if it was
    /// no Room (see CR 709.5b). A Room that becomes a copy remembers its own doors
    /// ([`Memo::Doors`]).
    pub(crate) fn with_own_doors(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        values: Copiable<L>,
    ) -> Result<Copiable<L>, Full> {
        if !t.can(Capability::Rooms) {
            return Ok(values);
        }
        let up = self.room_face(t, slot);
        if let Some(up) = up
            && !self.object(slot).flags.has(Flag::Copy)
        {
            self.remember(slot, Memo::Doors(up))?;
        }
        if !values.is_room(t) {
            return Ok(values);
        }
        let own = up
            .or_else(|| self.doors_under(slot))
            .unwrap_or(FaceIx::LOCKED);
        Ok(values.turned(t, own))
    }

    /// Unlocks the locked door `door` of the Room `permanent` for `player` (see [CR 709.5f]): "that
    /// permanent is given the appropriate unlocked designation". With `unlock` false it locks the
    /// unlocked one (see CR 709.5g). The Room stays the same object, with its timestamp. Returns what happened; nothing for a permanent with no such door.
    ///
    /// The abilities of the right half are behind those of the left while both doors are
    /// unlocked, so what remembers one of the Room's abilities by its index is given the new
    /// index: the uses of a limited ability, and the abilities waiting or on the stack.
    ///
    /// [CR 709.5f]: https://yawgatog.com/resources/magic-rules/#R7095f
    pub fn change_door(
        &mut self,
        t: &GameTable,
        permanent: Permanent<L>,
        door: Door,
        unlock: bool,
        player: Seat,
    ) -> Option<Event<L>> {
        let slot = permanent.slot();
        let from = self.room_face(t, slot)?;
        if door.is_unlocked(from) == unlock {
            return None;
        }
        let to = if unlock {
            door.unlock(from)
        } else {
            door.lock(from)
        };
        let card = self.object(slot).card;
        let left = t.def(card).face(FaceIx::FRONT).abilities.len();
        let left = u8::try_from(left).expect("a face of at most 64 abilities");
        self.object_mut(slot).face = to;
        self.flags.derived_dirty = true;
        if self.object(slot).flags.has(Flag::Copy) {
            self.effects.turn_copied_rooms(t, slot, to);
            self.memos.change_doors(slot, to);
        }
        let ended = self
            .memos
            .move_abilities(slot, |index| moved(index, from, to, left));
        self.settle_ended(ended);
        self.move_waiting_abilities(permanent, from, to, left);
        Some(Event::DoorChanged {
            object: permanent.into(),
            player,
            door,
            change: match (unlock, to) {
                (false, _) => DoorChange::Locked,
                (true, FaceIx::FUSED) => DoorChange::FullyUnlocked,
                (true, _) => DoorChange::Unlocked,
            },
        })
    }

    /// Has the abilities of the Room that wait to be put on the stack, or are on it, name the
    /// place the same ability has with the face `to` up. One whose door is locked now keeps
    /// naming the face it triggered from.
    fn move_waiting_abilities(
        &mut self,
        permanent: Permanent<L>,
        from: FaceIx,
        to: FaceIx,
        left: u8,
    ) {
        let source = Some(permanent.into());
        let own = |ability: vellum_card::FaceAbility| match ability {
            vellum_card::FaceAbility::Own(index) => moved(index.get(), from, to, left),
            vellum_card::FaceAbility::Grant(_) => None,
        };
        for trigger in self.triggers.as_mut_slice() {
            if trigger.of.source == source
                && trigger.of.face == from
                && let Some(index) = trigger.of.ability.face_ability().and_then(own)
            {
                trigger.of.face = to;
                trigger.of.ability = TriggeredAbility::own(AbilityIx::new(index));
            }
        }
        for entry in self.stack.as_mut_slice() {
            match &mut entry.item {
                StackItem::Triggered { of, .. } => {
                    if of.source == source
                        && of.face == from
                        && let Some(index) = of.ability.face_ability().and_then(own)
                    {
                        of.face = to;
                        of.ability = TriggeredAbility::own(AbilityIx::new(index));
                    }
                }
                StackItem::Activated { of, .. } => {
                    if of.source == source
                        && of.face == from
                        && let Some(index) = own(of.ability)
                    {
                        of.face = to;
                        of.ability = vellum_card::FaceAbility::own(index);
                    }
                }
                StackItem::Spell { .. } => {}
            }
        }
    }
}
