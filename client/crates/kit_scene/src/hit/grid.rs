//! The cell grid used to measure uncovered area and press targets on an element.

use glam::Vec2;
use kit_frame::frame::{Frame, StateBits, picking::PickTable};
use kit_space::arrange::upright_press_square;
use kit_ui::input::{Rect, Size};

use super::{
    Scratch, Shear, bounds, catches_anywhere, grid_area, hit_with_overlaps, intersection,
    is_within, redirect, within,
};

/// The cells `free_rect` and `covered` measure an element on: its box cut along the edges of
/// every box that overlaps it and can decide what a press reaches there, and then into cells no
/// larger than `CELL` points, so that the cells along a slanted edge of a card drawn in
/// perspective are small.
#[derive(Default)]
pub(super) struct Grid {
    pub(super) xs: Vec<f32>,
    pub(super) ys: Vec<f32>,
    /// The elements whose boxes overlap the element's and that can decide what a press inside
    /// its box reaches, itself among them.
    pub(super) candidates: Vec<u32>,
    /// Whether every candidate is the element or one of its descendants.
    pub(super) alone: bool,
    /// The largest width and height of a cell.
    cell: Vec2,
    /// The frame the grid's cells and boxes are measured in.
    shear: Shear,
    /// The area in `shear` coordinates that this grid covers.
    area: Rect,
    /// Precomputed hit-test and depth-plane data for `candidates`.
    pub(super) pick_table: PickTable,
}

/// The largest side of a cell, in logical points, and the most cuts a grid makes along one
/// axis to keep to it. A slanted edge through a cell leaves the cell out of the free area, so
/// beside each such edge the grid can miss up to a cell of an element's uncovered area.
pub const CELL: f32 = 4.0;
const MOST_CUTS: f32 = 64.0;

impl Grid {
    /// The grid for element `index`, from `near`: the elements other than arrows whose boxes
    /// may overlap its own, in index order, a superset of those that do.
    ///
    /// Of those, only the element, its descendants and what is drawn over the lowest of them
    /// can decide whether a press reaches it. Where an element drawn under all of them is the
    /// topmost to catch a press, none of them catches it, so the press reaches some other
    /// element whether or not that one is counted. Leaving such elements out keeps a card in
    /// a crowded row from being measured against every card drawn under it.
    ///
    /// The grid is measured in the frame `shear` maps the screen to. With a shear, its area is
    /// the element's whole box in that frame: its clip, a rectangle on screen, is a
    /// parallelogram there, and a press tested outside it reaches nothing anyway.
    pub(super) fn new(frame: &Frame, index: u32, near: &[u32], shear: Shear) -> Self {
        let mut grid = Self::default();
        grid.build(frame, index, near, shear, &mut Vec::new());
        grid
    }

    /// `new`, built in this grid's buffers in place of what they held, with `overlapping` as
    /// a buffer for the elements whose boxes overlap the element's.
    pub(super) fn build(
        &mut self,
        frame: &Frame,
        index: u32,
        near: &[u32],
        shear: Shear,
        overlapping: &mut Vec<(u32, bool)>,
    ) {
        let area = if shear == Shear::NONE {
            grid_area(frame, index)
        } else {
            shear.bounds(&frame.resolved[index as usize])
        };
        self.build_candidates(frame, index, near, area, shear, overlapping);
        self.build_cells(frame, index, area, near.len(), shear);
    }

    /// Finds the candidates that can decide a press inside `area` without cutting cells yet.
    pub(super) fn build_candidates(
        &mut self,
        frame: &Frame,
        index: u32,
        near: &[u32],
        area: Rect,
        shear: Shear,
        overlapping: &mut Vec<(u32, bool)>,
    ) {
        self.xs.clear();
        self.ys.clear();
        let box_of = |other: u32| shear.bounds(&frame.resolved[other as usize]);
        overlapping.clear();
        let mut lowest = index;
        for &other in near {
            if other != index && intersection(area, box_of(other)).is_none() {
                continue;
            }
            let inside = is_within(frame, other, index);
            if inside && frame.compare_paint(lowest, other).is_gt() {
                lowest = other;
            }
            overlapping.push((other, inside));
        }
        self.candidates.clear();
        self.candidates.reserve(overlapping.len() + 1);
        let mut alone = true;
        for &(other, inside) in &*overlapping {
            if !inside && !frame.may_paint_over(other, lowest) {
                continue;
            }
            alone &= inside;
            self.candidates.push(other);
        }
        if self.candidates.binary_search(&index).is_err() {
            // An element with an empty area overlaps nothing, itself included.
            self.candidates.push(index);
            self.candidates.sort_unstable();
        }
        self.candidates
            .sort_unstable_by(|&a, &b| frame.compare_paint(b, a));
        self.alone = alone;
        self.shear = shear;
        self.area = area;
    }

    /// Whether `index` is unobstructed inside `area` so the entire `area` is free without
    /// testing individual cells.
    pub(super) fn clear_whole(&self, frame: &Frame, index: u32, area: Rect) -> bool {
        let element = &frame.resolved[index as usize];
        if !self.alone || !catches_anywhere(element) {
            return false;
        }
        if self
            .candidates
            .iter()
            .any(|&other| frame.resolved[other as usize].state.has(StateBits::SHOWN))
        {
            return false;
        }
        Self::clear_corners(frame, index, area)
    }

    /// Whether the four inset corners of `area` lie inside `index` and its clip. Combined with
    /// an unblocked `PickTable`, this proves the entire `area` is free.
    pub(super) fn clear_corners(frame: &Frame, index: u32, area: Rect) -> bool {
        if area.width <= 0.0 || area.height <= 0.0 {
            return false;
        }
        let element = &frame.resolved[index as usize];
        let inset = 0.01_f32.min(area.width / 4.0).min(area.height / 4.0);
        let (left, right) = (area.x + inset, area.right() - inset);
        let (top, bottom) = (area.y + inset, area.bottom() - inset);
        [
            Vec2::new(left, top),
            Vec2::new(right, top),
            Vec2::new(right, bottom),
            Vec2::new(left, bottom),
        ]
        .into_iter()
        .all(|point| within(element, point))
    }

    /// Cuts `area` into cells along `CELL` and the edges of the surviving `pick_table` entries
    /// (when specialized), skipping candidates already proved strictly behind `index`.
    pub(super) fn build_cells_from_pick_table(
        &mut self,
        frame: &Frame,
        index: u32,
        area: Rect,
        shear: Shear,
    ) {
        self.build_cells_from_pick_table_with(frame, index, area, shear, CELL, MOST_CUTS);
    }

    /// [`Self::build_cells_from_pick_table`] with an explicit cell size and maximum uniform cuts
    /// per axis. Used by `uncovered_point` to try a coarse grid before falling back to `CELL`.
    pub(super) fn build_cells_from_pick_table_with(
        &mut self,
        frame: &Frame,
        index: u32,
        area: Rect,
        shear: Shear,
        cell_size: f32,
        most_cuts: f32,
    ) {
        let box_of = |other: u32| shear.bounds(&frame.resolved[other as usize]);
        let room = most_cuts as usize + 1 + 2 * self.candidates.len() + 4;
        let Self {
            xs,
            ys,
            candidates,
            pick_table,
            ..
        } = self;
        let mut cell = Vec2::ZERO;
        for (edges, start, length, side) in [
            (&mut *xs, area.x, area.width, &mut cell.x),
            (&mut *ys, area.y, area.height, &mut cell.y),
        ] {
            edges.clear();
            edges.reserve(room);
            let cuts = (length / cell_size).ceil().clamp(1.0, most_cuts) as u32;
            edges.extend((0..=cuts).map(|cut| start + length * cut as f32 / cuts as f32));
            *side = length / cuts as f32;
        }
        let mut add_edges = |other: u32| {
            if other == index {
                return;
            }
            if let Some(shared) = intersection(area, box_of(other)) {
                xs.extend([shared.x, shared.right()]);
                ys.extend([shared.y, shared.bottom()]);
            }
        };
        if pick_table.can_fast_path() {
            for other in pick_table.indices() {
                add_edges(other);
            }
        } else {
            for &other in &*candidates {
                add_edges(other);
            }
        }
        if shear != Shear::NONE {
            for corner in frame.resolved[index as usize].corners {
                xs.push(corner.x - shear.lean * corner.y);
                ys.push(corner.y);
            }
        }
        for edges in [xs, ys] {
            edges.sort_by(f32::total_cmp);
            edges.dedup_by(|a, b| (*a - *b).abs() < 0.001);
        }
        self.cell = cell;
    }

    /// Cuts `area` into cells along `CELL` and the edges of `candidates`.
    pub(super) fn build_cells(
        &mut self,
        frame: &Frame,
        index: u32,
        area: Rect,
        near_len: usize,
        shear: Shear,
    ) {
        let box_of = |other: u32| shear.bounds(&frame.resolved[other as usize]);
        // Room for the even cuts, two edges for each overlapping box and four leaning corners,
        // so that the edges are gathered without growing the vectors.
        let room = MOST_CUTS as usize + 1 + 2 * near_len + 4;
        let Self {
            xs, ys, candidates, ..
        } = self;
        let mut cell = Vec2::ZERO;
        for (edges, start, length, side) in [
            (&mut *xs, area.x, area.width, &mut cell.x),
            (&mut *ys, area.y, area.height, &mut cell.y),
        ] {
            edges.clear();
            edges.reserve(room);
            let cuts = (length / CELL).ceil().clamp(1.0, MOST_CUTS) as u32;
            edges.extend((0..=cuts).map(|cut| start + length * cut as f32 / cuts as f32));
            *side = length / cuts as f32;
        }
        for &other in &*candidates {
            if other == index {
                continue;
            }
            if let Some(shared) = intersection(area, box_of(other)) {
                xs.extend([shared.x, shared.right()]);
                ys.extend([shared.y, shared.bottom()]);
            }
        }
        if shear != Shear::NONE {
            // A card drawn in perspective leans its two sides a little differently, so in the
            // sheared frame they stand a fraction of a point off the box's edges. Cut there too,
            // or the cells along both sides would each hold a sliver outside the card and be
            // lost, a cell from each side of the free area.
            for corner in frame.resolved[index as usize].corners {
                xs.push(corner.x - shear.lean * corner.y);
                ys.push(corner.y);
            }
        }
        for edges in [xs, ys] {
            edges.sort_by(f32::total_cmp);
            edges.dedup_by(|a, b| (*a - *b).abs() < 0.001);
        }
        self.cell = cell;
    }

    /// Whether a square centred on element `index`, larger than `min` by two cells on each
    /// axis, lies inside the element and its clip and overlaps no other candidate's box except
    /// its descendants'. Then a press anywhere in it reaches the element or a descendant, and
    /// the cells wholly inside it, which `free_cells` finds free, span at least `min`: the
    /// grid would find a free rectangle that large, so it need not be built.
    pub(super) fn clear_square(&self, frame: &Frame, index: u32, min: Size) -> bool {
        let element = &frame.resolved[index as usize];
        if !catches_anywhere(element) {
            return false;
        }
        let centre = element.corners.iter().copied().sum::<Vec2>() / 4.0;
        let half = (Vec2::new(min.width, min.height) + 2.0 * self.cell) / 2.0;
        let square = Rect {
            x: centre.x - half.x,
            y: centre.y - half.y,
            width: 2.0 * half.x,
            height: 2.0 * half.y,
        };
        let corners = [
            centre - half,
            Vec2::new(centre.x + half.x, centre.y - half.y),
            centre + half,
            Vec2::new(centre.x - half.x, centre.y + half.y),
        ];
        // The quadrilateral and the clip are convex, so they hold the square when they hold
        // its corners.
        if !corners.iter().all(|&corner| within(element, corner)) {
            return false;
        }
        if self.pick_table.can_fast_path() {
            return self.pick_table.indices().all(|other| {
                other == index
                    || intersection(square, bounds(&frame.resolved[other as usize])).is_none()
            });
        }
        self.candidates.iter().all(|&other| {
            other == index
                || is_within(frame, other, index)
                || intersection(square, bounds(&frame.resolved[other as usize])).is_none()
        })
    }

    /// A slanted edge can cut the outer cells of a strip that still holds a full
    /// square. Try the projected edges directly after the upright grid misses.
    pub(super) fn fits_between_edges(&self, frame: &Frame, index: u32, min: Size) -> bool {
        // Bound the polygon splits in crowded stacks. Each blocker can split the
        // remaining set of centres along up to eight edges.
        const MAX_BLOCKERS: usize = 4;
        let side = min.width.max(min.height);
        if self.area.width < side || self.area.height < side {
            return false;
        }
        let target = &frame.resolved[index as usize];
        // A shown card can redirect a press to its host even behind the card.
        let host = target
            .state
            .has(StateBits::SHOWN)
            .then(|| frame.show_host(target.id))
            .flatten();
        let blockers = || {
            self.pick_table
                .indices()
                .filter(|&other| other != index)
                .chain(host)
        };
        if blockers().nth(MAX_BLOCKERS).is_some() {
            return false;
        }
        // Treat even a clipped or crossing blocker as covering its whole face.
        let Some(square) = upright_press_square(
            target.corners,
            self.area,
            side,
            blockers().map(|other| frame.resolved[other as usize].corners),
        ) else {
            return false;
        };
        let centre = (square[0] + square[2]) / 2.0;
        square
            .into_iter()
            .chain([centre])
            .all(|point| self.reaches(frame, index, point))
    }

    /// The largest rectangle of free cells at least `min` large, by area, or with `first` the
    /// first one found. `open` is a buffer for the search.
    ///
    /// Rectangles are tried by left column, then right column, then bottom row, and a later one
    /// replaces the best only when its area is strictly larger. Two shortcuts skip work without
    /// changing which rectangle that order finds. Once a row is closed for one `left`, it stays
    /// closed for every wider run, so only the rows between the first and last open row are
    /// visited. And without `first`, no rectangle whose area cannot exceed the best one found can
    /// replace it: a run between `left` and `right` is not scanned when its width times the
    /// height of the open rows cannot, and the search stops at a `left` whose width to the
    /// grid's right edge times the grid's height cannot. Float subtraction and multiplication
    /// of non-negative values never decrease when an operand grows, so these bounds hold
    /// exactly.
    pub(super) fn search(
        &self,
        free: &[bool],
        min: Size,
        first: bool,
        open: &mut Vec<bool>,
    ) -> Option<Rect> {
        let columns = self.xs.len() - 1;
        self.search_by(|row, column| free[row * columns + column], min, first, open)
    }

    /// `search`, asking `free` whether the cell in a row and column is free.
    #[inline]
    fn search_by(
        &self,
        mut free: impl FnMut(usize, usize) -> bool,
        min: Size,
        first: bool,
        open: &mut Vec<bool>,
    ) -> Option<Rect> {
        let (columns, rows) = (self.xs.len() - 1, self.ys.len() - 1);
        let mut best: Option<(f32, Rect)> = None;
        let cannot_beat = |best: Option<(f32, Rect)>, bound: f32| {
            !first && best.is_some_and(|(most, _)| bound <= most)
        };
        let full_height = self.ys[rows] - self.ys[0];
        // `open[row]` is whether every cell from `left` to `right` in that row is free. One
        // buffer serves every `left`, so a search allocates once, not once per column: focus
        // listing searches every interactive element's grid when a prompt opens.
        open.clear();
        open.resize(rows, true);
        for left in 0..columns {
            if self.xs[columns] - self.xs[left] < min.width
                || cannot_beat(best, (self.xs[columns] - self.xs[left]) * full_height)
            {
                break;
            }
            open.fill(true);
            // Every row outside `low..high` is closed.
            let (mut low, mut high) = (0, rows);
            for right in left..columns {
                let width = self.xs[right + 1] - self.xs[left];
                let mut first_open = None;
                let mut last_open = low;
                for (row, open) in open.iter_mut().enumerate().take(high).skip(low) {
                    *open &= free(row, right);
                    if *open {
                        first_open.get_or_insert(row);
                        last_open = row;
                    }
                }
                let Some(first_open) = first_open else {
                    // Wider runs from `left` hold no free cell either.
                    break;
                };
                (low, high) = (first_open, last_open + 1);
                if self.ys[high] - self.ys[low] < min.height {
                    // Wider runs from `left` can only close more rows.
                    break;
                }
                if width < min.width || cannot_beat(best, width * (self.ys[high] - self.ys[low])) {
                    continue;
                }
                let mut top = low;
                for (bottom, &open) in open.iter().enumerate().take(high).skip(low) {
                    if !open {
                        top = bottom + 1;
                        continue;
                    }
                    let height = self.ys[bottom + 1] - self.ys[top];
                    if height < min.height {
                        continue;
                    }
                    let area = width * height;
                    if best.is_none_or(|(most, _)| area > most) {
                        best = Some((
                            area,
                            Rect {
                                x: self.xs[left],
                                y: self.ys[top],
                                width,
                                height,
                            },
                        ));
                        if first {
                            return best.map(|(_, rect)| rect);
                        }
                    }
                }
            }
        }
        best.map(|(_, rect)| rect)
    }

    /// Builds the precomputed hit-test and depth-plane table for `self.candidates` and
    /// specializes it for repeated reachability queries against `index` over `self.area`.
    pub(super) fn prepare_pick(&mut self, frame: &Frame, index: u32) {
        frame.fill_pick_table(
            self.candidates.iter().copied(),
            catches_anywhere,
            &mut self.pick_table,
        );
        let has_descendants_or_shown = self.candidates.iter().any(|&other| {
            let node = &frame.resolved[other as usize];
            catches_anywhere(node)
                && ((other != index && is_within(frame, other, index))
                    || node.state.has(StateBits::SHOWN))
        });
        let area_corners = [
            self.shear.to_screen(Vec2::new(self.area.x, self.area.y)),
            self.shear
                .to_screen(Vec2::new(self.area.right(), self.area.y)),
            self.shear
                .to_screen(Vec2::new(self.area.right(), self.area.bottom())),
            self.shear
                .to_screen(Vec2::new(self.area.x, self.area.bottom())),
        ];
        self.pick_table
            .specialize_for_target(index, area_corners, has_descendants_or_shown);
    }

    /// Whether a press at `point`, in the grid's frame, reaches element `index` or one of its
    /// descendants. Requires `prepare_pick` (or `free_cells`) to have been called for this grid.
    pub(super) fn reaches(&self, frame: &Frame, index: u32, point: Vec2) -> bool {
        let point = self.shear.to_screen(point);
        if self.pick_table.can_fast_path() {
            return self.pick_table.target_reached_at(point, &mut None);
        }
        self.pick_table
            .pick(point)
            .is_some_and(|at| is_within(frame, redirect(frame, point, at), index))
    }

    /// Whether each cell is free, row by row. With `whole`, a press at the cell's centre and
    /// just inside each of its corners must reach the element; otherwise only at its centre.
    /// Written into `free` in place of what it held.
    ///
    /// Returns how many points it tested for a press, which is what the work costs.
    pub(super) fn free_cells(
        &mut self,
        frame: &Frame,
        index: u32,
        whole: bool,
        free: &mut Vec<bool>,
    ) -> u64 {
        self.prepare_pick(frame, index);
        self.free_cells_prepared(frame, index, whole, free)
    }

    /// [`Self::free_cells`] when `prepare_pick` has already been called for this grid.
    pub(super) fn free_cells_prepared(
        &self,
        frame: &Frame,
        index: u32,
        whole: bool,
        free: &mut Vec<bool>,
    ) -> u64 {
        self.free_cells_prepared_with_centres(frame, index, whole, &[], free)
    }

    /// [`Self::free_cells_prepared`], reusing per-cell centre reachability from `covered_at_least`
    /// when `centre_state` is non-empty (`0` untested, `1` blocked, `2` reached).
    pub(super) fn free_cells_prepared_with_centres(
        &self,
        frame: &Frame,
        index: u32,
        whole: bool,
        centre_state: &[u8],
        free: &mut Vec<bool>,
    ) -> u64 {
        let mut probes = 0;
        let columns = self.xs.len() - 1;
        let rows = self.ys.len() - 1;
        free.clear();
        free.reserve(columns * rows);
        let mut last_blocker = None;
        let has_centres = centre_state.len() == columns * rows;
        for row in 0..rows {
            for column in 0..columns {
                let known = if has_centres {
                    centre_state[row * columns + column]
                } else {
                    0
                };
                if known == 1 {
                    free.push(false);
                    continue;
                }
                let (reached, tested) = if known == 2 {
                    self.cell_free_known_center(frame, index, column, row, whole, &mut last_blocker)
                } else {
                    self.cell_free(frame, index, column, row, whole, &mut last_blocker)
                };
                probes += tested;
                free.push(reached);
            }
        }
        probes
    }

    /// [`Self::cell_free`] when the cell's centre is already known to reach `index`.
    #[inline]
    fn cell_free_known_center(
        &self,
        frame: &Frame,
        index: u32,
        column: usize,
        row: usize,
        whole: bool,
        last_blocker: &mut Option<usize>,
    ) -> (bool, u64) {
        if !whole {
            return (true, 0);
        }
        let xs = [self.xs[column], self.xs[column + 1]];
        let ys = [self.ys[row], self.ys[row + 1]];
        let center = Vec2::new(f32::midpoint(xs[0], xs[1]), f32::midpoint(ys[0], ys[1]));
        let inset = 0.01_f32
            .min((xs[1] - xs[0]) / 4.0)
            .min((ys[1] - ys[0]) / 4.0);
        let (left, right) = (xs[0] + inset, xs[1] - inset);
        let (top, bottom) = (ys[0] + inset, ys[1] - inset);
        let corners = [
            Vec2::new(left, top),
            Vec2::new(right, top),
            Vec2::new(right, bottom),
            Vec2::new(left, bottom),
        ];
        if self.pick_table.can_fast_path() {
            let center = self.shear.to_screen(center);
            let corners = corners.map(|corner| self.shear.to_screen(corner));
            return self.pick_table.cell_reached_whole_with_center(
                center,
                corners,
                true,
                last_blocker,
            );
        }
        let mut tested = 0;
        let reached = corners.into_iter().all(|point| {
            tested += 1;
            self.reaches(frame, index, point)
        });
        (reached, tested)
    }

    /// Whether the cell in `column` and `row` is free (`free_cells`), and how many points it
    /// tested for a press. `last_blocker` is the guaranteed blocker that covered the last point
    /// tested on the fast path, which is tried first.
    #[inline]
    fn cell_free(
        &self,
        frame: &Frame,
        index: u32,
        column: usize,
        row: usize,
        whole: bool,
        last_blocker: &mut Option<usize>,
    ) -> (bool, u64) {
        let xs = [self.xs[column], self.xs[column + 1]];
        let ys = [self.ys[row], self.ys[row + 1]];
        let center = Vec2::new(f32::midpoint(xs[0], xs[1]), f32::midpoint(ys[0], ys[1]));
        let inset = 0.01_f32
            .min((xs[1] - xs[0]) / 4.0)
            .min((ys[1] - ys[0]) / 4.0);
        let (left, right) = (xs[0] + inset, xs[1] - inset);
        let (top, bottom) = (ys[0] + inset, ys[1] - inset);
        let corners = [
            Vec2::new(left, top),
            Vec2::new(right, top),
            Vec2::new(right, bottom),
            Vec2::new(left, bottom),
        ];
        if self.pick_table.can_fast_path() {
            let center = self.shear.to_screen(center);
            if !whole {
                return (self.pick_table.target_reached_at(center, last_blocker), 1);
            }
            let corners = corners.map(|corner| self.shear.to_screen(corner));
            return self
                .pick_table
                .cell_reached_whole(center, corners, last_blocker);
        }
        if !whole {
            return (self.reaches(frame, index, center), 1);
        }
        // A cell stops being tested at its first point a press does not reach.
        let mut tested = 0;
        let reached = [center].into_iter().chain(corners).all(|point| {
            tested += 1;
            self.reaches(frame, index, point)
        });
        (reached, tested)
    }

    /// `search` with `first`, finding which cells are free (`free_cells_prepared` with
    /// `whole`) only for the columns the search reaches, as it reaches them. The search stops
    /// at the first rectangle large enough, often before the grid's last columns, and a cell
    /// is free or not whichever order the cells are tested in. `free` and `tested` are buffers.
    pub(super) fn first_free_rect(
        &self,
        frame: &Frame,
        index: u32,
        min: Size,
        free: &mut Vec<bool>,
        tested: &mut Vec<bool>,
        open: &mut Vec<bool>,
    ) -> Option<Rect> {
        let (columns, rows) = (self.xs.len() - 1, self.ys.len() - 1);
        free.clear();
        free.resize(columns * rows, false);
        tested.clear();
        tested.resize(columns, false);
        let mut last_blocker = None;
        self.search_by(
            |row, column| {
                if !std::mem::replace(&mut tested[column], true) {
                    for row in 0..rows {
                        free[row * columns + column] = self
                            .cell_free(frame, index, column, row, true, &mut last_blocker)
                            .0;
                    }
                }
                free[row * columns + column]
            },
            min,
            true,
            open,
        )
    }
}

/// Tries to find a reachable uncovered rectangle on a coarse grid before falling back to `CELL`.
pub(super) fn try_coarse_uncovered_point(
    frame: &Frame,
    index: u32,
    area: Rect,
    scratch: &mut Scratch,
) -> Option<Vec2> {
    const COARSE_CELL: f32 = 16.0;
    const COARSE_MOST_CUTS: f32 = 16.0;
    scratch.grid.build_cells_from_pick_table_with(
        frame,
        index,
        area,
        Shear::NONE,
        COARSE_CELL,
        COARSE_MOST_CUTS,
    );
    scratch.probes +=
        scratch
            .grid
            .free_cells_prepared_with_centres(frame, index, true, &[], &mut scratch.free);
    let rect = scratch
        .grid
        .search(&scratch.free, Size::default(), false, &mut scratch.open)?;
    let centre = rect.centre();
    if hit_with_overlaps(frame, &scratch.overlaps, centre)
        .is_some_and(|at| is_within(frame, at, index))
    {
        scratch.last_free_rect = Some(rect);
        return Some(centre);
    }
    None
}
