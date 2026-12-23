//! The scroll that shows a Saga while one of its chapter abilities is on the stack, as MTG Arena
//! draws it (`9NBkUDWlVXc` 35:02.4 to 35:05.3): it flares up closed and unrolls from its middle as
//! the ability goes on the stack, with the Saga's art and its chapters' numerals, and burns away
//! when the last of them has left. The numerals of the chapters that wait are bright. Its picture is a face of its own
//! (`Plate::scroll`), and the numerals are drawn over it in the style of the chapter plates.
//!
//! The table's pass finds the Saga (`Scrolls::follow`). The scroll itself is written once the
//! flat layer is laid out (`Table::write_chapter_scroll`), so that it can take a place in the
//! profile's `chapter.scroll` slot that covers no permanent, no pile, no text and no control.
//! Where no place is free, it is not drawn.

use std::cell::Cell;

use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::atlas::{FaceSize, Tier};
use kit_base::data::profiles::{Align, SlotName};
use kit_base::geometry::Rect;
use kit_base::pose::Pose;
use kit_frame::frame::vfx::{SCROLL_BURN_CUT, SCROLL_BURN_PAD};
use kit_frame::frame::{
    Band, CHAPTER_SCROLL, Draw, FrameBuilder, NameRef, Resolved, Role, ScreenClip, StateBits, Vfx,
};
use kit_scene::hit::{intersection, visible_bounds};
use kit_ui::input::FaceId;
use vellum_protocol::protocol::ObjectId;

use super::Place;
use super::badges::{Badges, On};
use super::labels::ABILITY_ROLE;
use super::scene::Table;
use super::stack::{StackPlacement, card_bounds};
use crate::faces::{CARD_BACK, Faces, ListedFace};

/// A Saga with a chapter ability on the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Saga {
    /// The permanent the abilities came from, which may have left since.
    pub(super) source: Option<ObjectId>,
    /// The Saga's face, and the face of its scroll.
    pub(super) face: FaceId,
    pub(super) scroll: FaceId,
    /// How many chapters it has.
    pub(super) chapters: u8,
    /// The chapters on the stack: bit `n` stands for chapter `n`.
    pub(super) waiting: u32,
}

impl Saga {
    fn same(&self, other: &Self) -> bool {
        (self.source, self.face) == (other.source, other.face)
    }
}

/// What the scroll does in this frame, with its times in nanoseconds since the client started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Scroll {
    #[default]
    Closed,
    /// It has shown the Saga since the time, or been open all along with none.
    Open(Saga, Option<u64>),
    /// It burns away since the time.
    Burning(Saga, u64),
}

/// The scroll's state between frames. Drawing reads the table without changing it, so the state
/// is in cells, and two tables are equal whatever they hold.
#[derive(Clone, Debug, Default)]
pub(super) struct Scrolls {
    state: Cell<Scroll>,
    /// Where the scroll was drawn last, which it keeps for as long as nothing comes there.
    at: Cell<Option<Rect>>,
}

impl PartialEq for Scrolls {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Scrolls {
    /// Follows `saga`, the one whose chapter ability is topmost on the stack at `now`, if any. A
    /// scroll takes `open` nanoseconds to unroll, which it finishes even if its ability has gone,
    /// and `burn` to burn, and the next unrolls after that. `playing` says that a script plays: a
    /// stack the player is shown already full, as after a reconnection, has its scroll open.
    pub(super) fn follow(
        &self,
        saga: Option<Saga>,
        now: u64,
        (open, burn): (u64, u64),
        playing: bool,
    ) {
        let state = match (self.state.get(), saga) {
            (Scroll::Open(shown, since), Some(saga)) if shown.same(&saga) => {
                Scroll::Open(saga, since)
            }
            (Scroll::Open(shown, Some(since)), _) if now.saturating_sub(since) < open => {
                Scroll::Open(shown, Some(since))
            }
            (Scroll::Open(shown, _), _) => Scroll::Burning(shown, now),
            (Scroll::Burning(shown, since), _) if now.saturating_sub(since) < burn => {
                Scroll::Burning(shown, since)
            }
            (Scroll::Burning(..), Some(saga)) => Scroll::Open(saga, Some(now)),
            (Scroll::Closed, Some(saga)) => Scroll::Open(saga, playing.then_some(now)),
            (Scroll::Closed | Scroll::Burning(..), None) => Scroll::Closed,
        };
        if state == Scroll::Closed {
            self.at.set(None);
        }
        self.state.set(state);
    }
}

/// How much of the scroll shows, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    /// How far through its opening it is: it flares up closed, and then its rolls part.
    open: f32,
    /// How far it has burnt.
    burnt: f32,
    opacity: f32,
}

/// Whether the scroll fades in and out: in the Baseline tier and with reduced motion.
fn fades(builder: &FrameBuilder) -> bool {
    builder.tier() != Tier::Enhanced || builder.reduced_motion()
}

impl Table {
    /// How long the scroll takes to unroll and to burn in this frame's tier, in nanoseconds.
    pub(super) fn scroll_times(&self, builder: &FrameBuilder) -> (u64, u64) {
        let tuning = self.data().own.chapter_scroll;
        let ns = |ms: f32| (ms * 1e6) as u64;
        if fades(builder) {
            return (ns(tuning.fade_ms), ns(tuning.fade_ms));
        }
        (ns(tuning.unroll_ms), ns(tuning.burn_ms))
    }

    /// Writes the scroll at `now` with its faces from `faces` and its numerals from `badges`,
    /// after every other element of the frame. The Enhanced tier unrolls and burns it, and the
    /// Baseline tier and reduced motion fade it.
    pub fn write_chapter_scroll(
        &self,
        now: u64,
        (faces, badges): (&Faces, &Badges),
        builder: &mut FrameBuilder,
    ) {
        let tuning = self.data().own.chapter_scroll;
        let share = |since: u64, ms: f32| {
            #[expect(clippy::cast_precision_loss, reason = "an age of under a few seconds")]
            let age = now.saturating_sub(since) as f32 / 1e6;
            (age / ms).clamp(0.0, 1.0)
        };
        let plain = fades(builder);
        let still = Shown {
            open: 1.0,
            burnt: 0.0,
            opacity: 1.0,
        };
        let (saga, shown) = match self.scrolls.state.get() {
            Scroll::Closed => return,
            Scroll::Open(saga, None) => (saga, still),
            Scroll::Open(saga, Some(since)) if plain => {
                let opacity = share(since, tuning.fade_ms);
                (saga, Shown { opacity, ..still })
            }
            Scroll::Open(saga, Some(since)) => {
                let open = share(since, tuning.unroll_ms);
                let opacity = (open / (0.5 * tuning.closed)).min(1.0);
                let shown = Shown {
                    open,
                    opacity,
                    ..still
                };
                (saga, shown)
            }
            Scroll::Burning(saga, since) if plain => {
                let opacity = 1.0 - share(since, tuning.fade_ms);
                (saga, Shown { opacity, ..still })
            }
            Scroll::Burning(saga, since) => {
                let burnt = share(since, tuning.burn_ms);
                (saga, Shown { burnt, ..still })
            }
        };
        let moving = shown != still;
        if moving {
            builder.animate_ambient();
        }
        let Some(rect) = self.scroll_place(tuning.least, moving, builder) else {
            return;
        };
        let look = (faces, badges);
        self.write_scroll(&saga, rect, (shown, moving), look, builder);
    }

    /// Where the scroll stands: where it stood, while nothing has come there, and otherwise the
    /// free place nearest its slot's left edge, and nearest its middle or, where the profile
    /// aligns the slot's end, its foot. It is as large as the stack's card or as little as `least`
    /// of it. A scroll that is `moving` stays where it is.
    fn scroll_place(&self, least: f32, moving: bool, builder: &FrameBuilder) -> Option<Rect> {
        /// How the sizes tried go down from the stack card's, and how many places are tried
        /// across and down the slot.
        const SIZES: u8 = 4;
        const ACROSS: u8 = 6;
        const DOWN: u8 = 9;
        let kept = self.scrolls.at.get();
        if moving && kept.is_some() {
            return kept;
        }
        let profile = self.profile();
        let area = profile.slot(SlotName::ChapterScroll)?.rect;
        let from_foot = (profile.data().slots.get(&SlotName::ChapterScroll))
            .is_some_and(|slot| slot.align_y == Align::End);
        let full = self.scroll_height();
        let card = self.camera().data.card;
        // A line of text that comes over it, as a turn's banner does, passes in a moment.
        if let Some(rect) = kept.filter(|rect| self.clear_of_objects(*rect, builder)) {
            return Some(rect);
        }
        let found = (0..SIZES).find_map(|size| {
            let share = f32::from(size) / f32::from(SIZES - 1);
            let height = full * (1.0 - share * (1.0 - least));
            let width = height * card.width / card.height;
            let room = Vec2::new(area.width - width, area.height - height);
            if room.min_element() < 0.0 {
                return None;
            }
            let place = |across: u8, down: f32| Rect {
                x: area.x + room.x * f32::from(across) / f32::from(ACROSS - 1),
                y: area.y + room.y * down,
                width,
                height,
            };
            (0..ACROSS * DOWN)
                .map(|nth| {
                    let (across, down) = (nth / DOWN, nth % DOWN);
                    if from_foot {
                        return place(across, 1.0 - f32::from(down) / f32::from(DOWN - 1));
                    }
                    // The middle first, then a step above it, a step below it and so on.
                    let step = f32::from(down.div_ceil(2)) / f32::from(DOWN - 1);
                    let side = if down % 2 == 1 { -step } else { step };
                    place(across, 0.5 + side)
                })
                .find(|rect| self.free(*rect, builder))
        });
        self.scrolls.at.set(found);
        found
    }

    /// The height of the stack's front card in logical points.
    fn scroll_height(&self) -> f32 {
        let card = self.camera().data.card;
        match &self.layout().stack {
            StackPlacement::Anchored(data) => data.height * self.camera().window.size.height,
            StackPlacement::Centred(data) => data
                .preferred_width
                .map_or(data.height, |width| width * card.height / card.width),
        }
    }

    /// Whether a scroll at `rect` would cover nothing: no object (`clear_of_objects`) and no line
    /// of text.
    fn free(&self, rect: Rect, builder: &FrameBuilder) -> bool {
        self.clear_of_objects(rect, builder)
            && builder.written_lines().all(|(line, element)| {
                element.opacity <= 0.0 || intersection(self.with_gap(rect), line.rect).is_none()
            })
    }

    /// Whether a scroll at `rect` would cover no card, pile or ability at rest on the table, none
    /// that the playing script brings there, and no control of the flat layer.
    fn clear_of_objects(&self, rect: Rect, builder: &FrameBuilder) -> bool {
        let rect = self.with_gap(rect);
        let clear = |other: Rect| intersection(rect, other).is_none();
        let cards = (self.objects().cards.iter().flatten())
            .filter(|object| object.visible)
            .all(|object| clear(card_bounds(self.camera(), object.pose)));
        cards
            && builder.resolved_elements().iter().all(|element| {
                let state = element.state;
                let still = !state.has(StateBits::MOVING) && !state.has(StateBits::HOVERED);
                let bounds = if element.place == kit_frame::frame::Place::Layer {
                    (element.interactive || element.role == Role::Icon)
                        .then(|| visible_bounds(element))
                } else if element.role == ABILITY_ROLE {
                    // A chapter's numeral stands half below its card.
                    Some(visible_bounds(element).map(|bounds| self.with_gap(self.with_gap(bounds))))
                } else {
                    (still && matches!(element.role, Role::Card | Role::Pile))
                        .then(|| visible_bounds(element))
                };
                element.opacity <= 0.0 || bounds.flatten().is_none_or(clear)
            })
    }

    /// `rect` with the scroll's gap round it.
    fn with_gap(&self, rect: Rect) -> Rect {
        let gap = self.data().own.chapter_scroll.gap;
        Rect {
            x: rect.x - gap,
            y: rect.y - gap,
            width: rect.width + 2.0 * gap,
            height: rect.height + 2.0 * gap,
        }
    }

    /// The pose of a scroll at `rect`, moved `down` the window by some logical points.
    fn scroll_pose(&self, rect: Rect, down: f32, opacity: f32) -> Pose {
        let camera = self.camera();
        let size = camera.window.size;
        let centre = rect.centre();
        let ndc = size.ndc(centre.x, centre.y + down);
        let depth = self.data().revealed.depth;
        Pose {
            opacity,
            ..camera.screen_pose(ndc, depth, Quat::IDENTITY, rect.height / size.height)
        }
    }

    /// Writes the element and the records of `saga`'s scroll at `rect`.
    fn write_scroll(
        &self,
        saga: &Saga,
        rect: Rect,
        (shown, moving): (Shown, bool),
        (faces, badges): (&Faces, &Badges),
        builder: &mut FrameBuilder,
    ) {
        let camera = self.camera();
        let whole = self.scroll_pose(rect, 0.0, shown.opacity);
        let listed = faces.list().get(saga.face);
        let name = listed
            .and_then(|face| face.names.first())
            .map_or("", String::as_str);
        let moving = u32::from(moving) * StateBits::MOVING;
        let at = builder.resolved(
            name,
            Resolved {
                id: CHAPTER_SCROLL,
                parent: u32::MAX,
                role: Role::Icon,
                name: NameRef::default(),
                place: Place::Revealed.into(),
                pose: Some(whole),
                corners: camera.card_corners(whole.transform()),
                depth: camera.depth(whole.position),
                opacity: shown.opacity,
                clip: None,
                interactive: false,
                state: StateBits(StateBits::PASSES | StateBits::PAINTED | moving),
                face: faces.board_layer_of(saga.scroll),
                count: 1,
                annotations: Default::default(),
            },
        );
        // While its picture is still on its way, the numerals alone would say nothing.
        if let Some(seen) = self.write_sheet((at, saga.scroll), rect, shown, faces, builder) {
            let band = builder.node_band(at);
            let on = On {
                pose: whole,
                band: band.records(Band::RaisedMarks),
                opacity: shown.opacity,
                show_copy_label: false,
            };
            let tuning = self.data().own.chapter_scroll;
            let numerals = (saga.chapters, saga.waiting);
            // A numeral shows once the parchment under it does, and burns with it.
            badges.write_scroll_numerals(numerals, &tuning, &on, builder, |at| {
                let points = rect.height / camera.data.card.height;
                seen.contains(rect.centre() + Vec2::new(at.x, -at.y) * points)
            });
            let colors = listed.map(ListedFace::effect_colors).unwrap_or_default();
            let tint = self.data().effects.palette().resolve(colors);
            write_fire(
                shown,
                (&whole, band.records(Band::Glows)),
                (tint, tuning.seed),
                builder,
            );
        }
        builder.clear_owner();
    }

    /// Writes the picture `scroll` as the element `at`, as far as `shown` has it unrolled or
    /// burnt, and returns the part of `rect` where its sheet shows. `None` when neither of its
    /// layers has landed.
    fn write_sheet(
        &self,
        (at, scroll): (u32, FaceId),
        rect: Rect,
        shown: Shown,
        faces: &Faces,
        builder: &mut FrameBuilder,
    ) -> Option<Rect> {
        // The picture's full-size layer once it has landed, or its board-size one.
        let full = (self.layout().style.full_card_faces)
            .then(|| faces.full_layers(Some(scroll)))
            .flatten();
        let (size, layer, back) = if let Some([full, back]) = full {
            (FaceSize::Full, full, back)
        } else {
            let back = faces.board_layer_of(CARD_BACK).unwrap_or(0);
            (FaceSize::Board, faces.board_layer_of(scroll)?, back)
        };
        let tint = [
            255,
            255,
            255,
            (shown.opacity * f32::from(u8::MAX)).round() as u8,
        ];
        let scale = self.camera().window.scale;
        let picture = |down: f32, cut: Option<Rect>, builder: &mut FrameBuilder| {
            let clip = cut.and_then(|cut| builder.screen_clip(ScreenClip::cut(cut, None), scale));
            let place = self.scroll_pose(rect, down, shown.opacity).transform();
            let draw = Draw::card(place, tint, size, layer, back, 0.0, 0.0)
                .with_face_cutout()
                .with_clip(clip.unwrap_or(0));
            builder.draw_card(at, Band::RaisedMarks, draw);
        };
        let tuning = self.data().own.chapter_scroll;
        let centre = rect.centre();
        if shown.open < 1.0 {
            // The rolls part from the middle of the sheet, which is cut where they are.
            let left = 1.0 - ((shown.open - tuning.closed) / (1.0 - tuning.closed)).max(0.0);
            let roll = rect.height * tuning.roll;
            let half = (rect.height / 2.0 - roll) * (1.0 - left * left);
            let strip = |y: f32, height: f32| Rect { y, height, ..rect };
            let inward = rect.height / 2.0 - roll - half;
            let seen = strip(centre.y - half, 2.0 * half);
            if half > 0.0 {
                picture(0.0, Some(seen), builder);
            }
            picture(inward, Some(strip(seen.y - roll, roll)), builder);
            picture(-inward, Some(strip(seen.bottom(), roll)), builder);
            return Some(seen);
        }
        if shown.burnt > 0.0 {
            // The fire runs in from every side (`fx/scroll.wgsl` draws it over the cut).
            let left = 1.0 - (shown.burnt / SCROLL_BURN_CUT).min(1.0);
            let size = Vec2::new(rect.width, rect.height) * left;
            let seen = Rect {
                x: centre.x - size.x / 2.0,
                y: centre.y - size.y / 2.0,
                width: size.x,
                height: size.y,
            };
            if left > 0.0 {
                picture(0.0, Some(seen), builder);
            }
            return Some(seen);
        }
        picture(0.0, None, builder);
        Some(rect)
    }
}

/// Writes the fire over a scroll at `pose` that is opening or burning, in `tint`. The Baseline
/// tier has none.
fn write_fire(
    shown: Shown,
    (pose, band): (&Pose, Band),
    (tint, seed): ([u8; 4], f32),
    builder: &mut FrameBuilder,
) {
    let (style, share) = if shown.open < 1.0 {
        (1, shown.open)
    } else {
        (0, shown.burnt)
    };
    if share <= 0.0 || builder.tier() != Tier::Enhanced {
        return;
    }
    let card = builder.card();
    let size = card + Vec2::splat(2.0 * SCROLL_BURN_PAD * card.x);
    let place = pose.upward()
        * Affine3A::from_scale_rotation_translation(size.extend(1.0), Quat::IDENTITY, Vec3::Z);
    let params = [share, 1.0, seed, size.y / size.x];
    let draw = Draw::vfx_styled(place, tint, Vfx::ScrollBurn, style, params);
    builder.draw(band, draw);
}

#[cfg(test)]
mod tests {
    use super::{Saga, Scroll, Scrolls};
    use kit_ui::input::FaceId;
    use vellum_protocol::protocol::ObjectId;

    /// How long a scroll takes to unroll and to burn.
    const TIMES: (u64, u64) = (300, 500);

    fn saga(slot: u16, waiting: u32) -> Saga {
        Saga {
            source: Some(ObjectId(slot)),
            face: FaceId(1),
            scroll: FaceId(2),
            chapters: 3,
            waiting,
        }
    }

    /// One scroll holds both of a Saga's chapters. When it has burnt away, the scroll of the
    /// Saga below it on the stack unrolls.
    #[test]
    fn the_next_sagas_scroll_unrolls_after_the_first_has_burnt() {
        let scrolls = Scrolls::default();
        let (first, second) = (saga(1, 0b0110), saga(2, 0b0010));
        scrolls.follow(Some(saga(1, 0b0010)), 10, TIMES, true);
        scrolls.follow(Some(first), 20, TIMES, true);
        assert_eq!(scrolls.state.get(), Scroll::Open(first, Some(10)));
        scrolls.follow(Some(second), 1000, TIMES, false);
        assert_eq!(scrolls.state.get(), Scroll::Burning(first, 1000));
        scrolls.follow(Some(second), 1500, TIMES, false);
        assert_eq!(scrolls.state.get(), Scroll::Open(second, Some(1500)));
        scrolls.follow(None, 2000, TIMES, false);
        scrolls.follow(None, 2500, TIMES, false);
        assert_eq!(scrolls.state.get(), Scroll::Closed);
    }

    /// A chapter that resolves at once still has its scroll unroll before it burns.
    #[test]
    fn a_scroll_unrolls_before_it_burns() {
        let scrolls = Scrolls::default();
        scrolls.follow(Some(saga(1, 0b0010)), 10, TIMES, true);
        scrolls.follow(None, 50, TIMES, true);
        assert_eq!(scrolls.state.get(), Scroll::Open(saga(1, 0b0010), Some(10)));
        scrolls.follow(None, 310, TIMES, false);
        assert_eq!(scrolls.state.get(), Scroll::Burning(saga(1, 0b0010), 310));
    }

    /// A stack that is there from the first frame, as after a reconnection, unrolls nothing.
    #[test]
    fn a_chapter_already_on_the_stack_has_its_scroll_open() {
        let scrolls = Scrolls::default();
        scrolls.follow(Some(saga(1, 0b0010)), 10, TIMES, false);
        assert_eq!(scrolls.state.get(), Scroll::Open(saga(1, 0b0010), None));
    }
}
