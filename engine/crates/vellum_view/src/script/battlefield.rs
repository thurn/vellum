//! Updates to the marks on a permanent as counters or Class levels change.

use super::build::Builder;
use super::moves::{counted, set_counters};
use super::{Act, Fact, Subject, Tally};
use crate::protocol::{Counter, CounterAction, DesignationView, DoorSide, ObjectId, StackItem};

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
        self.turn_up_with_counter(slot, counter, by, cause);
        let Some(mut object) = self.table.objects.get(&slot).cloned() else {
            return;
        };
        let had = counted(&object.counters, counter);
        let count = had.saturating_add(by).max(0);
        set_counters(&mut object, counter, count);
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
    }

    /// A permanent turned face up that gets a counter as it does (megamorph) turns over in a
    /// step before the counter's, so the counter is placed on the face that shows it
    /// ([CR 702.37b](https://yawgatog.com/resources/magic-rules/#R70237b): "As this permanent is
    /// turned face up, put a +1/+1 counter on it if its megamorph cost was paid to turn it face
    /// up."). The view's end says the face; the +1/+1 counter's
    /// power and toughness are left for the counter's own step.
    fn turn_up_with_counter(
        &mut self,
        slot: ObjectId,
        counter: Counter,
        by: i64,
        cause: Option<Subject>,
    ) {
        let (Some(now), Some(next)) =
            (self.table.objects.get(&slot), self.after.objects.get(&slot))
        else {
            return;
        };
        if now.facing == next.facing {
            return;
        }
        let mut object = now.clone();
        object.facing = next.facing;
        object.name.clone_from(&next.name);
        object.other_face.clone_from(&next.other_face);
        object.types.clone_from(&next.types);
        object.keywords.clone_from(&next.keywords);
        object.pt = next.pt;
        object.copy_pt = next.copy_pt;
        object.copy_name.clone_from(&next.copy_name);
        if counter == Counter::PlusOne
            && let Some(pt) = &mut object.pt
        {
            pt.power = pt.power.saturating_sub(by);
            pt.toughness = pt.toughness.saturating_sub(by);
        }
        self.emit(Act::Flip { object }, cause);
    }
}
