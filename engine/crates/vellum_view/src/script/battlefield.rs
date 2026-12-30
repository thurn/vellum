//! Updates to the marks on a permanent as counters or Class levels change.

use super::build::Builder;
use super::moves::{counted, set_counters};
use super::{Act, Fact, Subject, Tally};
use crate::protocol::{
    Counter, CounterAction, DesignationView, DoorSide, Facing, GameEvent, ObjectId, ObjectView,
    PaidCost, StackItem, TargetRef, ZoneName,
};

/// Apply a counter change to the badge and stats together. Reconstructing a permanent's
/// arrival from the final view must undo both before the script plays the change forward.
pub(super) fn change_counters(object: &mut ObjectView, counter: Counter, by: i64) {
    let had = counted(&object.counters, counter);
    let count = had.saturating_add(by).max(0);
    set_counters(object, counter, count);
    // The counter's own change to its creature shows with it
    // ([CR 122.1a](https://yawgatog.com/resources/magic-rules/#R1221a): "A +X/+Y counter
    // on a creature ... adds X to that object's power and Y to that object's toughness.
    // Similarly, -X/-Y counters subtract from power and toughness").
    let each = match counter {
        Counter::PlusOne => count.saturating_sub(had),
        Counter::MinusOne => had.saturating_sub(count),
        _ => 0,
    };
    if let Some(pt) = &mut object.pt {
        pt.power = pt.power.saturating_add(each);
        pt.toughness = pt.toughness.saturating_add(each);
    }
}

impl Builder<'_> {
    /// The next event can already use the new slot, even if the token leaves before
    /// the next view. Both slots show the same permanent until that event changes it.
    pub(super) fn split_tokens(&mut self, from: ObjectId, to: ObjectId, count: u64) {
        let Some(mut stack) = self.permanent(from) else {
            return;
        };
        let mut split = stack.clone();
        split.slot = to;
        split.count = count;
        stack.count = stack.count.saturating_sub(count).max(1);
        for object in [stack, split] {
            let fact = Fact::Object { object };
            self.emit(Act::Set { fact }, None);
        }
    }

    /// A new Class level is shown before the abilities that trigger from reaching it.
    pub(super) fn level_class(&mut self, slot: ObjectId, level: u8, cause: Option<Subject>) {
        let Some(mut object) = self.table.objects.get(&slot).cloned() else {
            return;
        };
        let designation = DesignationView::Level { level };
        if let Some(current) = object
            .designations
            .iter_mut()
            .find(|designation| matches!(designation, DesignationView::Level { .. }))
        {
            *current = designation;
        } else {
            object.designations.insert(0, designation);
        }
        self.emit(
            Act::Set {
                fact: Fact::Object { object },
            },
            cause,
        );
    }

    /// A door of the Room in `slot` is unlocked, or locked: one step that says which, whose record
    /// has the door and the name the Room has with it.
    pub(super) fn change_door(
        &mut self,
        slot: ObjectId,
        door: DoorSide,
        unlocked: bool,
        cause: Option<Subject>,
    ) {
        let Some(mut object) = self.table.objects.get(&slot).cloned() else {
            return;
        };
        let Some(doors) = &mut object.doors else {
            return;
        };
        doors.door_mut(door).unlocked = unlocked;
        object.name = doors.name();
        let fact = Fact::Door {
            object,
            door,
            unlocked,
        };
        self.emit(Act::Set { fact }, cause);
    }

    /// Whether `cause` is a station ability of the permanent in `slot`.
    fn stations(&self, cause: Option<Subject>, slot: ObjectId) -> bool {
        let Some(Subject::Ability { id }) = cause else {
            return false;
        };
        self.table.stack.iter().any(|entry| {
            entry.id == Some(id)
                && matches!(
                    entry.item,
                    StackItem::Ability { station: true, source: Some(source), .. } if source == slot
                )
        })
    }

    pub(super) fn counters(
        &mut self,
        slot: ObjectId,
        counter: Counter,
        by: i64,
        action: CounterAction,
        cause: Option<Subject>,
    ) {
        // A counter put on a permanent as it turns face up (megamorph) lands on its new face.
        self.turn_up(slot, cause);
        let Some(mut object) = self.table.objects.get(&slot).cloned() else {
            return;
        };
        change_counters(&mut object, counter, by);
        let action = if by > 0 && counter == Counter::Charge && self.stations(cause, slot) {
            CounterAction::Station
        } else {
            action
        };
        let tally = Tally::Counters {
            counter,
            object,
            action,
        };
        self.emit(Act::Count { tally }, cause);
        if by > 0 && counter == Counter::PlusOne {
            self.awaken(slot, cause);
        }
    }

    /// Awaken appends its land after the spell's ordinary targets. Show the change
    /// on that land before the spell and its arrow leave, even for a creature land.
    fn awaken(&mut self, slot: ObjectId, cause: Option<Subject>) {
        let Some(Subject::Object { slot: spell }) = cause else {
            return;
        };
        if !self.table.stack.iter().any(|entry| {
            matches!(
                &entry.item,
                StackItem::Spell { slot: source, paid, targets, .. }
                    if *source == spell && paid.contains(&PaidCost::Awaken)
                        && targets.last() == Some(&TargetRef::Object {slot})
            )
        }) {
            return;
        }
        let (Some(mut object), Some(next)) = (self.permanent(slot), self.after.objects.get(&slot))
        else {
            return;
        };
        if next.zone != ZoneName::Battlefield {
            return;
        }
        object.types.clone_from(&next.types);
        object.pt = next.pt;
        object.copy_pt = next.copy_pt;
        object.summoning_sick = next.summoning_sick;
        object.ability_changes.clone_from(&next.ability_changes);
        self.open = false;
        self.emit(
            Act::Set {
                fact: Fact::Object { object },
            },
            cause,
        );
    }

    /// The permanent in `slot` turns face up, in a step before what follows from it: the counter
    /// of a megamorph cost ([CR 702.37b](https://yawgatog.com/resources/magic-rules/#R70237b): "As
    /// this permanent is turned face up, put a +1/+1 counter on it if its megamorph cost was paid
    /// to turn it face up."), and an ability that triggers on it, which goes on the stack from the
    /// card with its new face (`VBLoMG5n7uQ` 58:39.0). The view's end says the face. The power and
    /// toughness of the counters it has not been given yet are left for their own steps.
    ///
    /// A permanent that has left the battlefield by the view's end shows its face as it leaves.
    pub(super) fn turn_up(&mut self, slot: ObjectId, cause: Option<Subject>) {
        let (Some(now), Some(next)) =
            (self.table.objects.get(&slot), self.after.objects.get(&slot))
        else {
            return;
        };
        if now.facing != Facing::Down
            || next.facing != Facing::Up
            || now.zone != ZoneName::Battlefield
            || next.zone != ZoneName::Battlefield
        {
            return;
        }
        let mut object = now.clone();
        object.facing = next.facing;
        object.name.clone_from(&next.name);
        object.other_face.clone_from(&next.other_face);
        object.types.clone_from(&next.types);
        object.keywords.clone_from(&next.keywords);
        object.ward.clone_from(&next.ward);
        object.pt = next.pt;
        object.copy_pt = next.copy_pt;
        object.face_down_type.clone_from(&next.face_down_type);
        object.face_down_rules.clone_from(&next.face_down_rules);
        object.copy_name.clone_from(&next.copy_name);
        let coming = |counter| counted(&next.counters, counter) - counted(&now.counters, counter);
        let raised = coming(Counter::PlusOne) - coming(Counter::MinusOne);
        if let Some(pt) = &mut object.pt {
            pt.power = pt.power.saturating_sub(raised);
            pt.toughness = pt.toughness.saturating_sub(raised);
        }
        self.emit(Act::Flip { object }, cause);
    }

    /// Updates `host`'s stats and ability badges in the same beat an attached permanent (such as
    /// a Role token or Aura) arrives on it, so the host's numbers and keyword tiles change when
    /// the attachment appears rather than after the spell finishes resolving. When a second Role
    /// replaces a first one in the same view, `self.after` already holds the final numbers, so
    /// the host changes once directly from the old value to the final one.
    pub(super) fn sync_attached_host(&mut self, i: usize, host: ObjectId, cause: Option<Subject>) {
        let Some(mut now) = self.table.objects.get(&host).cloned() else {
            return;
        };
        let Some(end) = self.after.objects.get(&host) else {
            return;
        };
        if now.zone != ZoneName::Battlefield || end.zone != ZoneName::Battlefield {
            return;
        }
        let later = &self.events[i + 1..];
        let deferred = later.iter().any(|event| match *event {
            GameEvent::ZoneChange {
                slot,
                to: ZoneName::Battlefield,
                ..
            } => self
                .after
                .objects
                .get(&slot)
                .is_some_and(|o| o.attached_to == Some(host)),
            GameEvent::ZoneChange { slot, .. }
            | GameEvent::CountersAdded { slot, .. }
            | GameEvent::CountersRemoved { slot, .. } => slot == host,
            GameEvent::Attached { host: other, .. } => other == host,
            _ => false,
        });
        if deferred {
            return;
        }
        let pt_changed = now.pt != end.pt;
        let badges_changed = now.ability_changes != end.ability_changes
            || now.keywords != end.keywords
            || now.granted != end.granted
            || now.ward != end.ward;
        if !pt_changed && !badges_changed {
            return;
        }
        now.types.clone_from(&end.types);
        now.pt = end.pt;
        now.copy_pt = end.copy_pt;
        now.keywords.clone_from(&end.keywords);
        now.ability_changes.clone_from(&end.ability_changes);
        now.granted.clone_from(&end.granted);
        now.ward.clone_from(&end.ward);
        if pt_changed {
            self.emit(
                Act::Count {
                    tally: super::Tally::Stats { object: now },
                },
                cause,
            );
        } else {
            self.emit(
                Act::Set {
                    fact: super::Fact::Object { object: now },
                },
                cause,
            );
        }
    }
}
