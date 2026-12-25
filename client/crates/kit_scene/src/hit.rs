//! Hit testing: which element a press at a point reaches, and where an element can be pressed
//! (docs/vellum-3d.md, "The test driver" and the "Reachable" rule of "Interface checks").
//!
//! The frame picks the frontmost node at each point, taking its clip and the depth of
//! overlapping cards into account.

use glam::Vec2;

use kit_frame::frame::{Frame, Place, Resolved, Role, StateBits, picking::Area};
use kit_ui::input::{Rect, Size};
use kit_ui::layout::{Layer, PointerTarget};

mod coverage;
pub(crate) use coverage::covered_at_least;
pub use coverage::{Coverage, covered_more_than};
mod grid;
pub use grid::CELL;
use grid::Grid;
mod margin;
mod shear;
use margin::near_card;
pub use margin::{PRESS_MARGIN, has_press_square, press_area};
use shear::Shear;

/// The index of the element a press at `point` (in logical points) reaches, if any.
#[must_use]
pub fn hit(frame: &Frame, point: Vec2) -> Option<u32> {
    hit_where(frame, point, |_| true)
}

/// [`hit`], using a spatial index already built for `frame` so picking inspects only the
/// elements whose boxes touch `point`'s cell rather than every resolved element in the frame.
#[must_use]
pub fn hit_with_overlaps(frame: &Frame, overlaps: &Overlaps, point: Vec2) -> Option<u32> {
    let index = frame
        .pick_from(
            point,
            overlaps.at_point(point).iter().copied(),
            catches_anywhere,
        )
        .or_else(|| near_card(frame, point, |_| true))?;
    Some(redirect(frame, point, index))
}

/// The route reached by one pointer pick.
pub enum PointerHit {
    Layer(PointerTarget),
    Table(u32),
    Blocked,
    Empty,
}

/// Picks from the live screen layer and the last drawn table. Screen controls use current
/// layout so an input that scrolls or rebuilds the screen takes effect before the next draw.
#[must_use]
pub fn pointer(
    frame: &Frame,
    layer: &Layer,
    point: Vec2,
    open: bool,
    wheel: Option<(Vec2, f32)>,
    table_accepts: impl Fn(&Resolved) -> bool,
    region: impl Fn(&Resolved) -> bool,
) -> PointerHit {
    if let Some(target) = layer.pointer_target(point, open, wheel) {
        PointerHit::Layer(target)
    } else if layer.pointer_modal(open) {
        PointerHit::Blocked
    } else if let Some(index) = frame
        .pick(point, |node| {
            region(node)
                || ((node.place != Place::Layer || node.pose.is_some())
                    && catches_anywhere(node)
                    && table_accepts(node))
        })
        .or_else(|| {
            near_card(frame, point, |node| {
                (node.place != Place::Layer || node.pose.is_some()) && table_accepts(node)
            })
        })
    {
        PointerHit::Table(index)
    } else {
        PointerHit::Empty
    }
}

/// The frontmost hit accepted by a route's policy. A drag can look through the
/// item being carried to reach its destination.
pub(crate) fn hit_where(
    frame: &Frame,
    point: Vec2,
    accepts: impl Fn(&Resolved) -> bool,
) -> Option<u32> {
    let index = frame
        .pick(point, |element| {
            catches_anywhere(element) && accepts(element)
        })
        .or_else(|| near_card(frame, point, &accepts))?;
    Some(redirect(frame, point, index))
}

fn redirect(frame: &Frame, point: Vec2, index: u32) -> u32 {
    let element = &frame.resolved[index as usize];
    // A shown card is the picture of its screen element. When that element has its
    // own input action, find it through the picture, within both of their clips.
    let host = element
        .state
        .has(StateBits::SHOWN)
        .then(|| frame.show_host(element.id))
        .flatten()
        .filter(|&host| {
            let host = &frame.resolved[host as usize];
            host.interactive && within(host, point)
        });
    host.unwrap_or(index)
}

/// Elements of the flat layer drawn after `index` in paint order that can cover what lies under
/// them: painted panels (`StateBits::PAINTED`) with positive opacity outside `index`. A dimming
/// tint declared for controls that stay active (`StateBits::DIMMING | StateBits::PASSES`) is
/// skipped, and so is an element that is leaving (`StateBits::DEPARTING`), such as a dropdown's
/// list as it fades back into its field: it is drawn only until its leave ends, so it neither
/// blocks presses nor hides what lies under it.
pub fn panels_over(frame: &Frame, index: u32) -> impl Iterator<Item = u32> + '_ {
    frame
        .paint_order()
        .skip_while(move |&other| other != index)
        .skip(1)
        .filter(move |&other| {
            let element = &frame.resolved[other as usize];
            element.place == Place::Layer
                && element.state.has(StateBits::PAINTED)
                && !element.state.has(StateBits::DIMMING | StateBits::PASSES)
                && !element.state.has(StateBits::DEPARTING)
                && element.opacity > 0.0
                && !is_within(frame, other, index)
        })
}

/// The first covering panel (`panels_over`) drawn over element `index` at `point`, if any.
/// One the pointer goes through leaves a press at `point` reaching `index`, so `hit` misses it,
/// but its fill can obscure `index`.
#[must_use]
pub fn painted_over(frame: &Frame, index: u32, point: Vec2) -> Option<u32> {
    panels_over(frame, index).find(|&other| within(&frame.resolved[other as usize], point))
}

/// The largest rectangle, by area, inside element `index` where a press reaches that element
/// or one of its descendants. `None` when no part of it can be pressed.
#[must_use]
pub fn uncovered(frame: &Frame, index: u32) -> Option<Rect> {
    uncovered_in(frame, index, &mut Scratch::default())
}

/// `uncovered`, measured in `scratch`'s buffers, so that a caller that asks it of many
/// elements, as focus listing does of every control when a prompt opens, allocates only while
/// the buffers grow.
pub fn uncovered_in(frame: &Frame, index: u32, scratch: &mut Scratch) -> Option<Rect> {
    uncovered_in_near(frame, index, false, scratch)
}

/// `uncovered_in`, using `scratch.overlaps` when `use_overlaps` is true.
fn uncovered_in_near(
    frame: &Frame,
    index: u32,
    use_overlaps: bool,
    scratch: &mut Scratch,
) -> Option<Rect> {
    scratch.forget_prepared();
    let Scratch {
        grid,
        overlaps,
        near,
        overlapping,
        free,
        open,
        probes: scratch_probes,
        ..
    } = scratch;
    let area = grid_area(frame, index);
    if use_overlaps {
        overlaps.near_into(area, near);
    } else {
        everything_into(frame, near);
    }
    grid.build_candidates(frame, index, near, area, Shear::NONE, overlapping);
    if grid.clear_whole(frame, index, area) {
        return Some(area);
    }
    grid.build_cells(frame, index, area, near.len(), Shear::NONE);
    *scratch_probes += grid.free_cells(frame, index, true, free);
    grid.search(free, Size::default(), false, open)
}

/// A point where the full frame pick reaches the target or one of its descendants. A
/// crossing card can cover the centre of the sampled rectangle, and a narrow exposed edge
/// may hold a press even when it holds no full cell. Try the cell centres in both cases.
///
/// When `covered_at_least` measured the same element just before, in the same frame, its grid
/// is used as far as it got (`Scratch::prepared`) rather than built again: both build it from
/// the same area with the same candidates, so the answer is the same.
pub(crate) fn uncovered_point(frame: &Frame, index: u32, scratch: &mut Scratch) -> Option<Vec2> {
    scratch.last_free_rect = None;
    let prepared = (scratch.prepared.take())
        .filter(|&(at, _)| at == index)
        .map(|(_, stage)| stage);
    let centre_valid = prepared == Some(Prepared::Cells) && scratch.centre_valid;
    scratch.centre_valid = false;
    let element = &frame.resolved[index as usize];
    if let Some(area) = visible_bounds(element)
        && area.width > 0.0
        && area.height > 0.0
    {
        let centre = area.centre();
        scratch.probes += 1;
        if hit_with_overlaps(frame, &scratch.overlaps, centre)
            .is_some_and(|at| is_within(frame, at, index))
        {
            if let Some(stage) = prepared {
                scratch.last_free_rect = prepared_whole_free(frame, index, stage, &scratch.grid);
            }
            return Some(centre);
        }
    }
    let area = grid_area(frame, index);
    if prepared.is_none() {
        scratch.overlaps.near_into(area, &mut scratch.near);
        scratch.grid.build_candidates(
            frame,
            index,
            &scratch.near,
            area,
            Shear::NONE,
            &mut scratch.overlapping,
        );
    }
    if scratch.grid.clear_whole(frame, index, area) {
        let centre = area.centre();
        if hit_with_overlaps(frame, &scratch.overlaps, centre)
            .is_some_and(|at| is_within(frame, at, index))
        {
            scratch.last_free_rect = Some(area);
            return Some(centre);
        }
    }
    if prepared < Some(Prepared::Picked) {
        scratch.grid.prepare_pick(frame, index);
    }
    if scratch.grid.pick_table.can_fast_path()
        && scratch
            .grid
            .pick_table
            .single_blocker_covers(frame.resolved[index as usize].corners)
    {
        return None;
    }
    // When `covered_at_least` did not already build the fine grid, try a coarse grid first so
    // finding a press point on a mostly visible card with a covered centre does not test
    // thousands of 4×4 pt cells. Fall back to the fine `CELL` grid if the coarse grid finds none.
    if prepared < Some(Prepared::Cells) {
        if let Some(point) = grid::try_coarse_uncovered_point(frame, index, area, scratch) {
            return Some(point);
        }
        scratch
            .grid
            .build_cells_from_pick_table(frame, index, area, Shear::NONE);
    }
    let centres = if centre_valid {
        scratch.centre_state.as_slice()
    } else {
        &[]
    };
    scratch.probes += scratch.grid.free_cells_prepared_with_centres(
        frame,
        index,
        true,
        centres,
        &mut scratch.free,
    );
    if let Some(rect) =
        scratch
            .grid
            .search(&scratch.free, Size::default(), false, &mut scratch.open)
    {
        scratch.last_free_rect = Some(rect);
        let centre = rect.centre();
        if hit_with_overlaps(frame, &scratch.overlaps, centre)
            .is_some_and(|at| is_within(frame, at, index))
        {
            return Some(centre);
        }
    }
    let grid = &scratch.grid;
    for ys in grid.ys.windows(2) {
        for xs in grid.xs.windows(2) {
            let point = Vec2::new(f32::midpoint(xs[0], xs[1]), f32::midpoint(ys[0], ys[1]));
            if grid.reaches(frame, index, point)
                && hit_with_overlaps(frame, &scratch.overlaps, point)
                    .is_some_and(|at| is_within(frame, at, index))
            {
                return Some(point);
            }
        }
    }
    None
}

/// Returns `grid_area(frame, index)` when the grid prepared by `covered_at_least` already proves
/// the whole box is unobstructed and inside the element and its clip.
fn prepared_whole_free(frame: &Frame, index: u32, stage: Prepared, grid: &Grid) -> Option<Rect> {
    let grid_box = grid_area(frame, index);
    let whole_free = grid.clear_whole(frame, index, grid_box)
        || (stage >= Prepared::Picked
            && grid.pick_table.can_fast_path()
            && grid.pick_table.target_unblocked()
            && Grid::clear_corners(frame, index, grid_box));
    whole_free.then_some(grid_box)
}

/// The buffers `uncovered_in` measures an element in, kept between calls.
#[derive(Default)]
pub struct Scratch {
    /// The points tested for a press since `take_probes`, the work of measuring elements.
    probes: u64,
    grid: Grid,
    pub(crate) overlaps: Overlaps,
    near: Vec<u32>,
    overlapping: Vec<(u32, bool)>,
    free: Vec<bool>,
    /// Which columns of `grid` `Grid::first_free_rect` has tested.
    tested: Vec<bool>,
    open: Vec<bool>,
    cells: Vec<(usize, Vec2, f32)>,
    /// Per-cell centre reachability recorded by `covered_at_least` (`0` untested, `1` blocked,
    /// `2` reached) when `centre_valid` is true.
    centre_state: Vec<u8>,
    centre_valid: bool,
    pub(crate) last_free_rect: Option<Rect>,
    /// The element `covered_at_least` last measured and how far it built `grid` for it, which
    /// `uncovered_point` uses for the same element instead of building it again. Whoever lists
    /// a new frame clears it (`forget_prepared`), since an index names another element there.
    pub(crate) prepared: Option<(u32, Prepared)>,
}

/// How far `covered_at_least` built `Scratch::grid` for one element, in the order it builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Prepared {
    /// `Grid::build_candidates` over the element's `grid_area`, without a shear.
    Candidates,
    /// Then `Grid::prepare_pick`.
    Picked,
    /// Then `Grid::build_cells_from_pick_table` over the same area.
    Cells,
}

impl Scratch {
    /// The points tested for a press by `uncovered_in` since the last call, which is counted
    /// as the work of the frame the listing was made for.
    pub fn take_probes(&mut self) -> u64 {
        std::mem::take(&mut self.probes)
    }

    /// Forgets the grid `covered_at_least` left, before measuring in another frame.
    pub(crate) fn forget_prepared(&mut self) {
        self.prepared = None;
        self.centre_valid = false;
    }
}

/// The largest rectangle, by area, at least `min` large, inside element `index` where a press
/// reaches that element or one of its descendants.
///
/// The element's bounding box is cut into cells along the edges of every box that overlaps it
/// and can decide what a press there reaches, and into cells at most `CELL` points large. A cell
/// is free when a press at its centre and just inside each of its corners reaches the element.
/// The answer is the largest run of free cells that forms a rectangle. A slanted edge that cuts
/// a cell without reaching any of those five points is missed, which can only make the answer
/// slightly too large.
#[must_use]
pub fn free_rect(frame: &Frame, index: u32, min: Size) -> Option<Rect> {
    let mut grid = Grid::new(frame, index, &everything(frame), Shear::NONE);
    let free = &mut Vec::new();
    grid.free_cells(frame, index, true, free);
    grid.search(free, min, false, &mut Vec::new())
}

/// Whether element `index` has a rectangle at least `min` large where a press reaches it or one
/// of its descendants, upright or leaning as the element's own sides lean. `overlaps` must have
/// been built from `frame`. It stops at the first such rectangle, which is what the "reachable"
/// check asks.
///
/// If the upright grid misses, try fitting a square between the projected edges directly.
/// A table card leans toward the web's vanishing point (`Pose::shear`). A narrow one near a
/// window's edge may hold no upright square of `min` though a press across most of its width
/// reaches it. Then the grid search runs in the element's own leaning frame, where its sides
/// are upright: a rectangle there is a parallelogram on screen, `min.width` wide along every
/// line across it and `min.height` tall.
#[must_use]
pub fn has_free_rect(frame: &Frame, overlaps: &Overlaps, index: u32, min: Size) -> bool {
    has_free_rect_in(frame, overlaps, index, min, &mut Scratch::default())
}

/// [`has_free_rect`], measured in `scratch`'s buffers so repeated checks across a frame reuse
/// allocations.
#[must_use]
pub fn has_free_rect_in(
    frame: &Frame,
    overlaps: &Overlaps,
    index: u32,
    min: Size,
    scratch: &mut Scratch,
) -> bool {
    scratch.forget_prepared();
    let area = grid_area(frame, index);
    overlaps.near_into(area, &mut scratch.near);
    scratch.grid.build_candidates(
        frame,
        index,
        &scratch.near,
        area,
        Shear::NONE,
        &mut scratch.overlapping,
    );
    if area.width >= min.width
        && area.height >= min.height
        && scratch.grid.clear_whole(frame, index, area)
    {
        return true;
    }
    scratch.grid.prepare_pick(frame, index);
    if scratch.grid.pick_table.can_fast_path() {
        if scratch
            .grid
            .pick_table
            .single_blocker_covers(frame.resolved[index as usize].corners)
        {
            return false;
        }
        if scratch.grid.pick_table.target_unblocked()
            && area.width >= min.width
            && area.height >= min.height
            && Grid::clear_corners(frame, index, area)
        {
            return true;
        }
    }
    scratch
        .grid
        .build_cells_from_pick_table(frame, index, area, Shear::NONE);
    if scratch.grid.clear_square(frame, index, min) {
        return true;
    }
    if first_free_rect(frame, index, min, scratch).is_some()
        || scratch.grid.fits_between_edges(frame, index, min)
    {
        return true;
    }
    let shear = Shear::of(frame.resolved[index as usize].corners);
    if shear == Shear::NONE {
        return false;
    }
    let shear_area = shear.bounds(&frame.resolved[index as usize]);
    let screen_area = shear.screen_bounds(shear_area);
    overlaps.near_into(screen_area, &mut scratch.near);
    scratch.grid.build_candidates(
        frame,
        index,
        &scratch.near,
        shear_area,
        shear,
        &mut scratch.overlapping,
    );
    scratch.grid.prepare_pick(frame, index);
    scratch
        .grid
        .build_cells_from_pick_table(frame, index, shear_area, shear);
    first_free_rect(frame, index, min, scratch).is_some()
}

/// `Grid::first_free_rect` on `scratch.grid`, in `scratch`'s buffers.
fn first_free_rect(frame: &Frame, index: u32, min: Size, scratch: &mut Scratch) -> Option<Rect> {
    let Scratch {
        grid,
        free,
        tested,
        open,
        ..
    } = scratch;
    grid.first_free_rect(frame, index, min, free, tested, open)
}

/// The elements of a frame filed by the squares of the screen their boxes touch, so that finding
/// the elements whose boxes overlap an area costs about as much as there are near it, not as
/// many as the frame has. Built once per frame by the checks that ask this of every element.
#[derive(Default)]
pub struct Overlaps {
    /// The top left corner of the square at column 0 and row 0, and each square's side.
    origin: Vec2,
    side: f32,
    columns: usize,
    rows: usize,
    /// Each square lists the elements it touches in front-to-back paint order.
    squares: Vec<Vec<u32>>,
    /// Bounds in element order, with empty boxes for arrows and marks that never catch a press.
    boxes: Vec<Rect>,
}

/// The most squares `Overlaps` cuts the frame into along one axis.
const MOST_SQUARES: f32 = 64.0;

impl Overlaps {
    #[must_use]
    pub fn new(frame: &Frame) -> Self {
        let mut overlaps = Self::default();
        overlaps.rebuild(frame);
        overlaps
    }

    /// Rebuilds the spatial index for `frame` in place, reusing its existing buffers.
    pub(crate) fn rebuild(&mut self, frame: &Frame) {
        self.boxes.clear();
        self.boxes.extend(frame.resolved.iter().map(bounds));
        let (mut min, mut max) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for rect in &self.boxes {
            min = min.min(Vec2::new(rect.x, rect.y));
            max = max.max(Vec2::new(rect.right(), rect.bottom()));
        }
        if self.boxes.is_empty() {
            (min, max) = (Vec2::ZERO, Vec2::ONE);
        }
        let extent = (max - min).max(Vec2::ONE);
        let side = (extent.max_element() / MOST_SQUARES).max(1.0);
        let columns = (extent.x / side).ceil() as usize + 1;
        let rows = (extent.y / side).ceil() as usize + 1;
        self.origin = min;
        self.side = side;
        self.columns = columns;
        self.rows = rows;
        let needed = columns * rows;
        if self.squares.len() < needed {
            self.squares.resize_with(needed, Vec::new);
        } else {
            self.squares.truncate(needed);
        }
        for square in &mut self.squares {
            square.clear();
        }
        // Insert in front-to-back paint order so `at_point` yields candidates ready for
        // `Frame::pick_from` without sorting.
        for index in frame.paint_order().rev() {
            let element = &frame.resolved[index as usize];
            if never_catches(element.role) {
                // A decoration must also be absent from a direct scan of the boxes.
                self.boxes[index as usize] = Rect::default();
                continue;
            }
            let (left, top, right, bottom) = self.span(self.boxes[index as usize]);
            for row in top..=bottom {
                for column in left..=right {
                    self.squares[row * columns + column].push(index);
                }
            }
        }
    }

    /// The elements whose boxes touch the cell containing `point`, in front-to-back paint order.
    pub(crate) fn at_point(&self, point: Vec2) -> &[u32] {
        if self.squares.is_empty() || point.x < self.origin.x || point.y < self.origin.y {
            return &[];
        }
        let column = ((point.x - self.origin.x) / self.side).floor() as usize;
        let row = ((point.y - self.origin.y) / self.side).floor() as usize;
        if column >= self.columns || row >= self.rows {
            return &[];
        }
        &self.squares[row * self.columns + column]
    }

    /// The columns and rows of the squares `rect` touches, clamped to the frame's: left, top,
    /// right and bottom, inclusive.
    fn span(&self, rect: Rect) -> (usize, usize, usize, usize) {
        let cell = |value: f32, origin: f32, most: usize| {
            (((value - origin) / self.side).floor().max(0.0) as usize).min(most - 1)
        };
        (
            cell(rect.x, self.origin.x, self.columns),
            cell(rect.y, self.origin.y, self.rows),
            cell(rect.right(), self.origin.x, self.columns),
            cell(rect.bottom(), self.origin.y, self.rows),
        )
    }

    /// The elements, other than those that never catch a press, whose boxes share some area with `area`, in index order.
    fn near(&self, area: Rect) -> Vec<u32> {
        let mut near = Vec::new();
        self.near_into(area, &mut near);
        near
    }

    /// [`Self::near`], written into `near` in place of what it held.
    pub(crate) fn near_into(&self, area: Rect, near: &mut Vec<u32>) {
        near.clear();
        let (left, top, right, bottom) = self.span(area);
        for row in top..=bottom {
            for column in left..=right {
                let square = &self.squares[row * self.columns + column];
                // A pile can put each card in dozens of squares. Once the search would
                // collect as many entries as the frame has boxes, scan the boxes once
                // in index order to avoid sorting all those repeated indices.
                if near.len() + square.len() >= self.boxes.len() {
                    near.clear();
                    near.extend(self.boxes.iter().enumerate().filter_map(|(index, &rect)| {
                        intersection(area, rect).map(|_| index as u32)
                    }));
                    return;
                }
                near.extend(square);
            }
        }
        near.sort_unstable();
        near.dedup();
        near.retain(|&other| intersection(area, self.boxes[other as usize]).is_some());
    }
}

/// The elements that can be drawn over element `index`, share part of its box and catch a press,
/// other than its own descendants, in index order: what can keep a press from reaching it.
/// `overlaps` must have been built from `frame`.
#[must_use]
pub fn covering(frame: &Frame, overlaps: &Overlaps, index: u32) -> Vec<u32> {
    let mut over = overlaps.near(bounds(&frame.resolved[index as usize]));
    over.retain(|&other| {
        !is_within(frame, other, index)
            && catches_anywhere(&frame.resolved[other as usize])
            && frame.may_paint_over(other, index)
    });
    over
}

/// How much of element `index`'s area is covered by other elements, from 0 to 1, measured on
/// the same cells as `free_rect`, each counted by its centre.
#[must_use]
pub fn covered(frame: &Frame, index: u32) -> f32 {
    let mut grid = Grid::new(frame, index, &everything(frame), Shear::NONE);
    let element = &frame.resolved[index as usize];
    if grid.alone && catches_anywhere(element) {
        // Nothing but the element and its descendants overlaps it, and the element catches a
        // press anywhere inside it, so a press inside it always reaches it or a descendant.
        return 0.0;
    }
    let free = &mut Vec::new();
    grid.free_cells(frame, index, false, free);
    let columns = grid.xs.len() - 1;
    let (mut inside, mut open) = (0.0, 0.0);
    for (row, pair) in grid.ys.windows(2).enumerate() {
        for (column, xs) in grid.xs.windows(2).enumerate() {
            let center = Vec2::new(f32::midpoint(xs[0], xs[1]), f32::midpoint(pair[0], pair[1]));
            if !within(element, center) {
                continue;
            }
            let area = (xs[1] - xs[0]) * (pair[1] - pair[0]);
            inside += area;
            if free[row * columns + column] {
                open += area;
            }
        }
    }
    if inside <= 0.0 {
        return 0.0;
    }
    1.0 - open / inside
}

/// The axis-aligned bounding box of an element's corners, in logical points.
#[must_use]
pub fn bounds(element: &Resolved) -> Rect {
    corner_bounds(element.corners)
}

/// The axis-aligned box of four projected corners, in logical points.
#[must_use]
pub fn corner_bounds(corners: [Vec2; 4]) -> Rect {
    let min = corners.into_iter().fold(corners[0], Vec2::min);
    let max = corners.into_iter().fold(corners[0], Vec2::max);
    Rect {
        x: min.x,
        y: min.y,
        width: max.x - min.x,
        height: max.y - min.y,
    }
}

/// Whether `ancestor` is `index` or one of its ancestors in the tree.
#[must_use]
pub fn is_within(frame: &Frame, index: u32, ancestor: u32) -> bool {
    let mut at = index;
    while at != u32::MAX {
        if at == ancestor {
            return true;
        }
        at = frame.resolved[at as usize].parent;
    }
    false
}

/// The area two rectangles share, as a rectangle, or `None` when they only touch or are apart.
#[must_use]
pub fn intersection(a: Rect, b: Rect) -> Option<Rect> {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    let right = a.right().min(b.right());
    let bottom = a.bottom().min(b.bottom());
    (right > x && bottom > y).then_some(Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

/// Whether a press inside `element` lands on it, ignoring what covers it. One the pointer goes
/// through (`StateBits::PASSES`) never does.
fn catches_anywhere(element: &Resolved) -> bool {
    // Live pointer routing goes through an empty layout region. Its children can still take
    // presses, so ignore the region's own box when picking from a resolved frame.
    let layout_only = element.role == Role::Region
        && element.place == Place::Layer
        && !element.interactive
        && !element.state.has(StateBits::PAINTED);
    !layout_only
        && !never_catches(element.role)
        && element.opacity > 0.0
        && !element.state.has(StateBits::PASSES)
}

/// Whether an element of `role` never catches a press: a decoration.
fn never_catches(role: Role) -> bool {
    matches!(role, Role::Arrow | Role::Mark)
}

/// Whether `point` is inside the element's quadrilateral and its clip.
#[must_use]
pub fn within(element: &Resolved, point: Vec2) -> bool {
    Area::Quad(element.corners, element.clip).contains(point)
}

/// Every element of `frame` other than those that never catch a press, in index order.
fn everything(frame: &Frame) -> Vec<u32> {
    let mut all = Vec::new();
    everything_into(frame, &mut all);
    all
}

/// `everything`, written into `all` in place of what it held.
fn everything_into(frame: &Frame, all: &mut Vec<u32>) {
    all.clear();
    all.extend(
        (0..frame.resolved.len() as u32)
            .filter(|&index| !never_catches(frame.resolved[index as usize].role)),
    );
}

/// The part of an element's box a press can land on: its box cut to its clip, or `None` when
/// the clip hides all of it.
#[must_use]
pub fn visible_bounds(element: &Resolved) -> Option<Rect> {
    let area = bounds(element);
    match element.clip {
        Some(clip) => intersection(area, clip),
        None => Some(area),
    }
}

/// The area `Grid` measures element `index` on: its box, cut to its clip.
pub(crate) fn grid_area(frame: &Frame, index: u32) -> Rect {
    let element = &frame.resolved[index as usize];
    visible_bounds(element).unwrap_or_else(|| {
        let area = bounds(element);
        Rect {
            x: area.x,
            y: area.y,
            width: 0.0,
            height: 0.0,
        }
    })
}
