//! What the show does for the pointer: the hit test on each frame, and handing a card the
//! pointer holds or let go over to a script that moves it (`crate::pointer`).

use super::{Compiled, Show};
use crate::pointer::{self, Pointer};
use game_table::table::{Place, Table};
use glam::Vec2;
use kit_base::pose::{Pose, Segment};
use kit_frame::frame::Frame;
use vellum_protocol::protocol::{Side, ZoneName};

impl Show {
    /// The pointer on the table.
    #[must_use]
    pub fn pointer(&self) -> &Pointer {
        &self.pointer
    }

    /// Carries a card under the pointer at `now`. A card of the hand, or of a prompt's tray,
    /// keeps the size it had there when picked up, facing the camera, as a card dragged in the
    /// hand or in Arena's "Order Cards" screen does.
    pub fn carry_card(&mut self, slot: usize, at: Vec2, now: u64) {
        if self.pointer.held() != Some(slot)
            && self.table.in_tray(slot)
            && let Some(drawn) = self.drawn_pose(slot, now)
        {
            let camera = self.table.camera();
            let points = camera.data.card.height * camera.points_per_millimetre(drawn.position);
            let share = points * drawn.scale / camera.window.size.height;
            self.pointer.carry(slot, at, Some(share));
            return;
        }
        let table = &self.table;
        let hand = self.pointer.held() != Some(slot)
            && !table.in_tray(slot)
            && matches!(
                table.objects().card_place(slot),
                Some(Place::Card {
                    zone: ZoneName::Hand,
                    side: Side::YOU,
                    ..
                })
            );
        let hand_height = table.rest(slot).filter(|_| hand).map(|rest| {
            let camera = table.camera();
            let size = camera.window.size;
            let height =
                camera.data.card.height * rest.scale * camera.points_per_millimetre(rest.position);
            // On a narrow desktop window the web stage leaves room above and below it.
            // Its dragged card inherits that fit. The phone uses logical points directly.
            let fit = if table.profile().data().table.anchored.is_some() {
                let min_aspect = table.data().pointer.held_hand_stage_min_aspect;
                (size.width / (size.height * min_aspect)).min(1.0)
            } else {
                1.0
            };
            height / size.height * fit
        });
        self.pointer.carry(slot, at, hand_height);
    }

    /// Updates hover against the drawn frame, including cards that move under a still mouse.
    pub fn point(&mut self, frame: &mut Frame, now: u64) -> bool {
        let mut pointer = std::mem::replace(&mut self.pointer, Pointer::EMPTY);
        let pose_changed = pointer::update(
            &mut pointer,
            frame,
            // An opening card rests in its screen box while the table's hand is below
            // the window. Pick the pose before the hover lift, with that box applied.
            (
                |slot| self.drawn_pose(slot, now),
                |slot| self.table.in_tray(slot),
                |slot| self.table.in_box(slot),
                |slot| self.table.hoverable(slot),
            ),
            |slot, with| self.table.objects().related(slot, with),
            (now, self.table.camera()),
            &self.table.data().pointer,
        );
        self.pointer = pointer;
        pose_changed
    }

    /// Lets the cards `frame`, the frame just drawn, shows moving fall out of hover
    /// (`pointer::let_go_moving`).
    pub fn let_go_moving(&mut self, frame: &Frame) {
        pointer::let_go_moving(&mut self.pointer, frame);
    }

    /// Releases the card's drawn pose before the owning feature sends a command.
    pub fn release_card(&mut self, at: Option<Vec2>) -> Option<usize> {
        self.pointer
            .release(at, self.table.camera(), &self.table.data().pointer)
    }

    /// Record the new starting pose if the script takes a card from the pointer.
    pub(super) fn hand_over(&mut self, now: u64) {
        let Some(playing) = &mut self.playing else {
            return;
        };
        playing.pointer_handoff =
            playing
                .compiled
                .take_from_pointer(&mut self.pointer, &self.table, now);
        if playing.pointer_handoff.is_none() {
            return;
        }
        if let Some(playing) = self.playing.take() {
            self.write_record(playing.number, &playing.compiled);
            self.playing = Some(playing);
        }
    }

    /// Drops any in-flight scripts, effects, notices, and pointer holds, and rebuilds the table
    /// from the latest view that arrived.
    pub fn rebuild_latest(&mut self) {
        let Some(mut latest) = self.latest().cloned() else {
            return;
        };
        latest.view.script = None;
        self.playing = None;
        self.waiting.clear();
        self.played = None;
        self.prepared = None;
        self.effects.clear();
        self.active_effects.clear();
        self.card_effects.clear();
        self.notices.clear();
        self.pointer = Pointer::default();
        self.focused = None;
        self.push_update(Box::new(latest));
    }
}

impl Compiled {
    /// Start a moving card where the pointer holds it. Update the recording with the same
    /// changes so that replay checks see the motion the player sees.
    fn take_from_pointer(
        &mut self,
        pointer: &mut Pointer,
        table: &Table,
        now: u64,
    ) -> Option<usize> {
        let camera = table.camera();
        let tuning = &table.data().pointer;
        let slot = pointer.carried_slot(now, tuning.fall_ms)?;
        let track = self.tracks.get_mut(slot)?;
        let resting = track.segments().first()?.from;
        // A card can fly back to the same place, for example when a discard remains playable
        // from the graveyard. Starting that flight at the pointer would leave the card there.
        let last = track.segments().last()?.to;
        if last.position.distance(resting.position) <= camera.data.card.width / 2.0 {
            return None;
        }
        let from = pointer.hand_over(slot, &table.rest(slot)?, (now, camera), tuning)?;
        start_at_pointer(track.segments_mut().iter_mut(), resting, from);
        let recorded = self
            .segments
            .iter_mut()
            .filter(|record| record.slot == slot)
            .map(|record| &mut record.segment);
        start_at_pointer(recorded, resting, from);
        Some(slot)
    }
}

/// A slide and a flight can leave the hand together. Both must start at the pointer
/// to avoid a jump. Keep the card there during any holds before that first move.
fn start_at_pointer<'a>(
    segments: impl Iterator<Item = &'a mut Segment>,
    resting: Pose,
    from: Pose,
) {
    let mut leaves = None;
    for segment in segments {
        if segment.from != resting || leaves.is_some_and(|start| segment.start != start) {
            break;
        }
        segment.start_at(from);
        if segment.to == resting {
            segment.to = from;
        } else {
            leaves = Some(segment.start);
        }
    }
}
