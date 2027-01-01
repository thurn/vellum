//! Keeps a row still while a permanent's own trigger puts token copies of it there, as squad
//! does.
//!
//! A creatures' row is centred, so each card that enters moves every card already in it. Most
//! tokens open their place first and then appear in it. Here the cards already in the row stay
//! where they are, the copies appear beside them, and the whole row moves to its centre when
//! the script ends or before another card moves (`Motion::release_row`).

use game_table::table::{Group, Rest, Table, row_area, sideways};
use kit_base::pose::Pose;
use vellum_protocol::protocol::{ObjectView, StackItem, ZoneName};
use vellum_protocol::script::{Act, Step, Subject};

use super::Motion;
use crate::play::compile::nanoseconds;
use crate::play::record::Cause;
use crate::verbs::{self, Interval};

/// How much farther one card of a row may move than another, in millimetres, and the row still
/// count as having moved as a whole. A row that shrank or regrouped its cards moves them by
/// different amounts.
const TOGETHER: f32 = 1.0;

/// The cards kept off their resting places until `Motion::release_row`.
#[derive(Default)]
pub(super) struct HeldRow {
    slots: Vec<usize>,
    /// How long the row takes to reach its resting places afterwards: as long as the room for
    /// the copies would have taken to open.
    slide: u64,
}

impl Motion<'_> {
    /// How far left of where it now rests a row is kept, when `step` puts a permanent's token
    /// copy of itself there and the row has room for it beside the others. `None` when the row
    /// makes room as usual.
    pub(super) fn hold_row(&self, table: &Table, step: &Step, room: Interval) -> Option<f32> {
        if room.duration() == 0 {
            return None;
        }
        let copy = self.own_copy(step)?;
        let fresh = |slot: usize| self.fresh.rests.get(slot).and_then(Option::as_ref);
        let entered = fresh(usize::from(copy.slot.0))?;
        let group @ Group::Row { side, row } = Group::at(entered.place)? else {
            return None;
        };
        let mut shift: Option<f32> = None;
        for slot in self.members[group.index()].iter().map(|s| usize::from(s.0)) {
            let now = fresh(slot)?;
            let stands = self.placed(slot, u64::MAX)?;
            let moved = now.pose.position - stands.position;
            let first = *shift.get_or_insert(moved.x);
            let together = (moved.x - first).abs() <= TOGETHER
                && moved.y.abs() <= TOGETHER
                && (now.pose.scale - stands.scale).abs() <= f32::EPSILON
                && now.visible;
            if !together {
                return None;
            }
        }
        let shift = shift.filter(|shift| shift.abs() > f32::EPSILON)?;
        let card = table.camera().data.card;
        let width = if sideways(copy) {
            card.height
        } else {
            card.width
        };
        let half = width * entered.pose.scale / 2.0;
        let (area, _) = row_area((table.layout(), table.camera()), side, row);
        let mut beside = entered.pose;
        beside.position.x -= shift;
        let x = beside.position.x;
        let inside = x - half >= area.left && x + half <= area.right;
        (entered.visible && (inside || self.clear(table, group, beside))).then_some(shift)
    }

    /// Whether a card at `pose` is on the window and covers nothing that lies outside `row`. A
    /// row ends left of the room kept for a tall stack, which a card may stand in for a moment
    /// while the stack is short.
    fn clear(&self, table: &Table, row: Group, pose: Pose) -> bool {
        let camera = table.camera();
        let bounds = |pose: &Pose| {
            let corners = camera.card_corners(pose.transform());
            corners[1..]
                .iter()
                .fold((corners[0], corners[0]), |(low, high), &corner| {
                    (low.min(corner), high.max(corner))
                })
        };
        let (low, high) = bounds(&pose);
        let others = (self.rests.rests.iter().enumerate())
            .filter(|(slot, _)| self.groups.get(*slot).copied().flatten() != Some(row.index()))
            .filter_map(|(_, rest)| rest.as_ref())
            .chain(self.rests.abilities.iter().map(|(_, rest)| rest));
        low.x >= 0.0
            && high.x <= camera.window.size.width
            && others.filter(|rest| rest.visible).all(|rest| {
                let (from, to) = bounds(&rest.pose);
                from.x >= high.x || to.x <= low.x || from.y >= high.y || to.y <= low.y
            })
    }

    /// The token `step` puts onto the battlefield, if the step's cause is a triggered ability of
    /// a permanent with the token's name.
    fn own_copy<'s>(&self, step: &'s Step) -> Option<&'s ObjectView> {
        let Act::Appear {
            from: ZoneName::Nowhere,
            object,
            ..
        } = &step.act
        else {
            return None;
        };
        let Some(Subject::Ability { id }) = step.cause else {
            return None;
        };
        if !object.token || object.zone != ZoneName::Battlefield {
            return None;
        }
        let entry = (self.played.stack.iter()).find(|entry| entry.id == Some(id))?;
        matches!(
            &entry.item,
            StackItem::Ability { triggered: true, name, .. }
                if object.name.as_deref() == Some(name.as_str())
        )
        .then_some(object)
    }

    /// Keeps the card in `slot` where it stands while the `number`th step gives it another
    /// place in the row `copy` enters. Returns whether it does, which is only for cards of that
    /// row.
    pub(super) fn holds(&mut self, slot: usize, copy: usize, number: usize, own: Interval) -> bool {
        let group = |rest: Option<&Rest>| rest.and_then(|rest| Group::at(rest.place));
        let fresh = |slot: usize| self.fresh.rests.get(slot).and_then(Option::as_ref);
        if group(fresh(slot)) != group(fresh(copy)) {
            return false;
        }
        // Its track would otherwise begin where the table now says it rests.
        if self
            .tracks
            .get(slot)
            .is_none_or(|track| track.segments().is_empty())
            && let Some(pose) = self.placed(slot, own.from)
        {
            self.push(
                slot,
                verbs::instant(pose, pose, own.from),
                Cause::Change(number),
            );
        }
        self.hold(slot);
        true
    }

    /// Where the step's own card in `slot` goes: the place `to` it comes to rest at, or beside
    /// the row `held` in place, off `to` by as much as the row is (`hold_row`).
    pub(super) fn beside(
        &mut self,
        slot: usize,
        (to, held): (Option<Pose>, Option<(f32, usize)>),
        room: Interval,
    ) -> Option<Pose> {
        let (Some(mut pose), Some((shift, _))) = (to, held) else {
            return to;
        };
        self.hold(slot);
        self.held.slide = self.held.slide.max(room.duration());
        pose.position.x -= shift;
        Some(pose)
    }

    fn hold(&mut self, slot: usize) {
        if !self.held.slots.contains(&slot) {
            self.held.slots.push(slot);
        }
    }

    /// Slides the cards kept in place, from `at`, in milliseconds, to where they rest, as what
    /// closes up after the `number`th step. Returns when they get there, or `None` if no card
    /// was kept.
    pub(crate) fn release_row(&mut self, at: f64, number: usize) -> Option<f64> {
        let held = std::mem::take(&mut self.held);
        let from = nanoseconds(at);
        let over = Interval {
            from,
            to: from + held.slide,
        };
        let mut moved = false;
        for slot in held.slots {
            let rest = self.rests.rests.get(slot).and_then(Option::as_ref);
            if let Some(to) = rest.map(|rest| rest.pose)
                && let Some(from) = self.placed(slot, over.from)
                && from != to
            {
                self.push(slot, verbs::slide(from, to, over), Cause::Slide(number));
                moved = true;
            }
        }
        moved.then_some(at + held.slide as f64 / 1e6)
    }
}
