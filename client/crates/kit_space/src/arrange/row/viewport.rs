//! Selects which packs to show, keeping the rests of every other pack for animation.

use kit_base::geometry::{GroupWindow, ScrollAxis};

use glam::Vec2;

use super::super::press::{self, PressArea, Quad};
use super::{Camera, Group, Pack, Placed, Press, Projection, Row, Window, anchor};

/// Allow for rounding when widths and advances are accumulated in row coordinates.
const EDGE_EPSILON: f32 = 0.0001;

/// How far, in logical points, two items' sizes may differ and still count as the same, since
/// perspective draws the farther a little smaller.
const SAME_SIZE: f32 = 1.0;

/// How far each pack of an overlapped window starts past the one before it.
#[derive(Clone, Copy, Default)]
struct Advance {
    step: f32,
    /// Whether a pack's tucks take their own room on top of `step`, so that `step` is what its
    /// face shows. Otherwise the tucks use up part of `step`.
    past_tucks: bool,
}

pub(super) struct Layout<'a> {
    row: Row,
    groups: &'a [Group],
    packs: &'a [Pack],
    camera: &'a Camera,
    press: Press,
    project: &'a dyn Fn(&Placed) -> Projection,
}

impl<'a> Layout<'a> {
    pub(super) fn new(
        row: Row,
        groups: &'a [Group],
        packs: &'a [Pack],
        (camera, press): (&'a Camera, Press),
        project: &'a dyn Fn(&Placed) -> Projection,
    ) -> Self {
        Self {
            row,
            groups,
            packs,
            camera,
            press,
            project,
        }
    }

    pub(super) fn full(&self, width: f32, emit: &mut impl FnMut(Placed)) -> bool {
        if self.groups.iter().any(|group| group.anchor.is_some()) {
            let widths: Vec<_> = self.packs.iter().map(|pack| pack.width).collect();
            let (order, lefts) = anchor::arrange(self.groups, &widths, width, self.row);
            return self.draw_full(order.into_iter().zip(lefts), emit);
        }
        let lefts =
            self.packs
                .iter()
                .enumerate()
                .scan(self.row.start(width), |left, (index, pack)| {
                    let at = *left;
                    let gap = self.groups.get(index + 1).map_or(0.0, |next| {
                        self.row
                            .gap_between(self.groups[index].gap_class, next.gap_class)
                    });
                    *left += pack.width + gap;
                    Some((index, at))
                });
        self.draw_full(lefts, emit)
    }

    fn draw_full(
        &self,
        positions: impl Iterator<Item = (usize, f32)> + Clone,
        emit: &mut impl FnMut(Placed),
    ) -> bool {
        if !self.fits(positions.clone()) {
            return false;
        }
        let mut layer = 0;
        for (index, left) in positions {
            self.place(index, left, (true, &mut layer, false), emit);
        }
        true
    }

    pub(super) fn overflow(&self, offset: usize, emit: &mut impl FnMut(Placed)) -> Window {
        // An unfit pack has a hidden rest, but no scroll offset spent on it. A large pile
        // or a host with too many tucks cannot stop a later pack appearing or being scrolled to.
        let eligible: Vec<_> = (0..self.packs.len())
            .filter(|&index| self.fits(std::iter::once((index, self.row.left))))
            .collect();
        let (first, shown, advance) = self.select(&eligible, offset);
        let mut visible = self
            .positions(&eligible[first..first + shown], advance)
            .peekable();
        let first_visible = visible.peek().map_or(0, |&(index, _)| index);
        let (mut before, mut after) = (0, 0);
        let (mut layer, mut rest_layer) = (0, 0);
        for (index, pack) in self.packs.iter().enumerate() {
            let in_view = visible.next_if(|&(next, _)| next == index);
            let left = if let Some((_, left)) = in_view {
                left
            } else if index < first_visible {
                before += self.groups[index].copies;
                self.row.left
            } else {
                after += self.groups[index].copies;
                (self.row.right + self.row.gap)
                    .min(self.row.limit - pack.width)
                    .max(self.row.left)
            };
            // Hidden rests keep their depth for animation. Their layers cannot raise the
            // visible cards out of the row, even if hundreds of copies were skipped.
            let shown = in_view.is_some();
            let mut hidden = rest_layer;
            self.place(
                index,
                left,
                (shown, if shown { &mut layer } else { &mut hidden }, true),
                emit,
            );
            rest_layer += self.groups[index].copies + self.groups[index].tucks.len();
        }
        let last = if first + shown == eligible.len() {
            first
        } else {
            eligible.len() - 1
        };
        Window {
            scroll: GroupWindow {
                first,
                shown,
                last,
                axis: ScrollAxis::Horizontal,
            },
            before,
            after,
            unfit: eligible.len() < self.packs.len(),
        }
    }

    fn select(&self, eligible: &[usize], offset: usize) -> (usize, usize, Advance) {
        if eligible.is_empty() {
            return (0, 0, Advance::default());
        }
        let room = self.row.room();
        // Only a window's last pack needs its whole width, and the others a strip each, so the
        // narrowest pack bounds how many any window can hold.
        let narrowest = eligible
            .iter()
            .map(|&index| self.packs[index].width)
            .fold(f32::INFINITY, f32::min);
        let most = (((room - narrowest) / self.row.strip).floor() as usize)
            .saturating_add(1)
            .clamp(1, eligible.len());
        for shown in (1..=most).rev() {
            let first = offset.min(eligible.len() - shown);
            let indices = &eligible[first..first + shown];
            let (last, preceding) = indices.split_last().expect("the window has a pack");
            let overlapped = preceding.len();
            let remaining = room - self.packs[*last].width;
            if remaining < -EDGE_EPSILON {
                continue;
            }
            let fits = |past_tucks: bool| {
                let tucks: f32 = if past_tucks {
                    preceding
                        .iter()
                        .map(|&index| self.packs[index].left_peek)
                        .sum()
                } else {
                    0.0
                };
                let step = if overlapped == 0 {
                    0.0
                } else {
                    (remaining - tucks) / overlapped as f32
                };
                let advance = Advance { step, past_tucks };
                ((overlapped == 0 || step >= self.row.strip)
                    && self.fits(self.positions(indices, advance)))
                .then_some(advance)
            };
            // Equal steps can leave a permanent with several tucks too little of its face,
            // while its neighbours show more than they need.
            let tucked = preceding
                .iter()
                .any(|&index| self.packs[index].left_peek > 0.0);
            if let Some(advance) = fits(false).or_else(|| tucked.then(|| fits(true)).flatten()) {
                return (first, shown, advance);
            }
        }
        (0, 0, Advance::default())
    }

    fn positions<'b>(
        &'b self,
        indices: &'b [usize],
        advance: Advance,
    ) -> impl Iterator<Item = (usize, f32)> + Clone + 'b {
        indices.iter().scan(self.row.left, move |left, &index| {
            let at = *left;
            *left += advance.step;
            if advance.past_tucks {
                *left += self.packs[index].left_peek;
            }
            Some((index, at))
        })
    }

    fn place(
        &self,
        index: usize,
        left: f32,
        layer: (bool, &mut usize, bool),
        emit: &mut impl FnMut(Placed),
    ) {
        self.packs[index].place(&self.groups[index], index, self.row, left, layer, emit);
    }

    fn fits(&self, positions: impl Iterator<Item = (usize, f32)> + Clone) -> bool {
        // Each pack reserves its own width, even when a later pack starts before its end.
        if positions.clone().any(|(index, left)| {
            left < self.row.left - EDGE_EPSILON
                || left + self.packs[index].width > self.row.right + EDGE_EPSILON
        }) {
            return false;
        }
        // The precomputed strip covers plain faces. Check projected faces when tucks introduce
        // additional occlusion, using the same square witness as the generic layout solver.
        if self.press.square <= 0.0
            || !positions
                .clone()
                .any(|(index, _)| !self.groups[index].tucks.is_empty())
        {
            return true;
        }
        let screen = press::safe_area(self.camera);
        let mut surfaces = Vec::new();
        let mut layer = 0;
        for (index, left) in positions {
            self.place(index, left, (true, &mut layer, false), &mut |placed| {
                let (corners, pressable) = (self.project)(&placed);
                surfaces.push((Quad::new(corners), pressable));
            });
        }
        // An item with nothing over it is as easy to press as its size allows, which is for the
        // row's scale to decide. Asking an item smaller than the square for the whole square
        // dropped each such item with another tucked under it. An item smaller than the touch
        // target is pressed by the margin around it too, so it needs that margin on one side.
        surfaces
            .iter()
            .enumerate()
            .all(|(index, (quad, pressable))| {
                let mut over = (surfaces[index + 1..].iter())
                    .map(|(other, _)| other)
                    .filter(|other| other.bounds.overlaps(quad.bounds))
                    .peekable();
                !pressable
                    || (quad.has_area()
                        && !self.hemmed_in(quad, surfaces[..index].iter().map(|(under, _)| under))
                        && (over.peek().is_none()
                            || PressArea::upright(quad, &screen, self.press.square)
                                .witness(over)
                                .is_some()))
            })
    }

    /// Whether an item with the outline `quad`, smaller than the touch target, has too little
    /// margin left to make up the difference: one of the items `under` it shows past its edges
    /// there and takes the press. An item of the same size, such as a pile's copy, does not count.
    fn hemmed_in<'b>(&self, quad: &Quad, under: impl Iterator<Item = &'b Quad>) -> bool {
        let (item, size) = (quad.bounds, quad.bounds.max - quad.bounds.min);
        if size.min_element() >= self.press.target {
            return false;
        }
        let (mut before, mut after) = (
            Vec2::splat(self.press.margin),
            Vec2::splat(self.press.margin),
        );
        for under in under.filter(|under| under.bounds.overlaps(item)) {
            let under = under.bounds;
            if (under.max - under.min - size).abs().max_element() < SAME_SIZE {
                continue;
            }
            for axis in 0..2 {
                if under.min[axis] < item.min[axis] - EDGE_EPSILON {
                    before[axis] = 0.0;
                }
                if under.max[axis] > item.max[axis] + EDGE_EPSILON {
                    after[axis] = 0.0;
                }
            }
        }
        let whole = before.min_element().min(after.min_element()) > 0.0;
        !whole && (size + before + after).min_element() < self.press.target
    }
}
