//! Coverage queries for replay visibility and focus targets.

use glam::Vec2;
use kit_frame::frame::{Frame, Resolved};
use kit_ui::input::Rect;

use super::{
    Grid, Prepared, Scratch, Shear, catches_anywhere, everything, grid_area, is_within, redirect,
    within,
};

/// Whether [`super::covered`] exceeds `threshold`. Equality leaves the element visible.
#[must_use]
pub fn covered_more_than(frame: &Frame, index: u32, threshold: f32) -> bool {
    Coverage::new(frame).covered_more_than(index, threshold)
}

/// Exact coverage queries that share the candidate list and reuse grid storage for one frame.
pub struct Coverage<'a> {
    frame: &'a Frame,
    near: Vec<u32>,
    boxes: Vec<(u32, Rect)>,
    visits: usize,
    grid: Grid,
    overlapping: Vec<(u32, bool)>,
    cells: Vec<(Vec2, f32)>,
}

impl<'a> Coverage<'a> {
    /// Prepares the candidates in the same index order as [`super::covered`].
    #[must_use]
    pub fn new(frame: &'a Frame) -> Self {
        Self {
            frame,
            near: everything(frame),
            boxes: Vec::new(),
            visits: 0,
            grid: Grid::default(),
            overlapping: Vec::new(),
            cells: Vec::new(),
        }
    }

    /// The number of elements passed to the grid or used to build the bounds
    /// cache. Scanning a cached box alone does not visit the frame element.
    #[must_use]
    pub fn candidate_visits(&self) -> usize {
        self.visits
    }

    fn select_candidates(&mut self, area: Rect) {
        // Use the full list directly for a single query. On the second, save its
        // boxes in index order before reusing the list for nearby elements.
        if self.visits != 0 {
            if self.boxes.is_empty() {
                self.visits += self.near.len();
                self.boxes.extend(self.near.iter().map(|&other| {
                    (
                        other,
                        Shear::NONE.bounds(&self.frame.resolved[other as usize]),
                    )
                }));
            }
            // Even a transparent or pass-through element can cut the grid. Use
            // its whole box, leaving clips and empty areas to the exact grid.
            self.near.clear();
            self.near
                .extend(self.boxes.iter().filter_map(|&(other, b)| {
                    (b.x < area.right()
                        && b.right() > area.x
                        && b.y < area.bottom()
                        && b.bottom() > area.y)
                        .then_some(other)
                }));
        }
        self.visits += self.near.len();
    }

    /// Whether [`super::covered`] exceeds `threshold`. Equality leaves the element visible.
    #[must_use]
    pub fn covered_more_than(&mut self, index: u32, threshold: f32) -> bool {
        let frame = self.frame;
        self.cells.clear();
        let element = &frame.resolved[index as usize];
        let area = grid_area(frame, index);
        self.select_candidates(area);
        let grid = &mut self.grid;
        grid.build_candidates(
            frame,
            index,
            &self.near,
            area,
            Shear::NONE,
            &mut self.overlapping,
        );
        if grid.alone && catches_anywhere(element) {
            return 0.0 > threshold;
        }
        grid.prepare_pick(frame, index);
        if grid.pick_table.target_unblocked() {
            return 0.0 > threshold;
        }

        // Even an edge removed by pick specialization can change the centres or the rounding
        // of the sum. Keep every cut made by covered, without the focus listing's area estimates.
        grid.build_cells(frame, index, area, grid.candidates.len(), Shear::NONE);
        self.cells
            .reserve((grid.xs.len() - 1) * (grid.ys.len() - 1));
        let inside = inside_cells(grid, element, |_, point, area| {
            self.cells.push((point, area));
        });
        if inside <= 0.0 {
            return 0.0 > threshold;
        }
        let mut open = 0.0_f32;
        let mut last_blocker = None;
        for &(point, area) in &self.cells {
            let reached = if grid.pick_table.can_fast_path() {
                grid.pick_table
                    .target_reached_inside(point, &mut last_blocker)
            } else {
                grid.reaches(frame, index, point)
            };
            if reached {
                open += area;
                // Open area can only grow. Keep the subtraction after division, as in covered.
                if 1.0 - open / inside <= threshold {
                    return false;
                }
            }
        }
        1.0 - open / inside > threshold
    }
}

/// Visit the centres inside the clipped element in the same row order as `covered`.
fn inside_cells(grid: &Grid, element: &Resolved, mut add: impl FnMut(usize, Vec2, f32)) -> f32 {
    let columns = grid.xs.len() - 1;
    let mut inside = 0.0_f32;
    for (row, ys) in grid.ys.windows(2).enumerate() {
        let dy = ys[1] - ys[0];
        let cy = f32::midpoint(ys[0], ys[1]);
        for (column, xs) in grid.xs.windows(2).enumerate() {
            let point = Vec2::new(f32::midpoint(xs[0], xs[1]), cy);
            if within(element, point) {
                let cell_idx = row * columns + column;
                let cell_area = (xs[1] - xs[0]) * dy;
                inside += cell_area;
                add(cell_idx, point, cell_area);
            }
        }
    }
    inside
}

/// Whether coverage reaches `threshold`, using the same cell centres as `covered`. Once the
/// measured exposed area exceeds the allowance, the remaining cells cannot change the result.
pub(crate) fn covered_at_least(
    frame: &Frame,
    index: u32,
    threshold: f32,
    scratch: &mut Scratch,
) -> bool {
    scratch.centre_valid = false;
    let area = grid_area(frame, index);
    scratch.overlaps.near_into(area, &mut scratch.near);
    scratch.grid.build_candidates(
        frame,
        index,
        &scratch.near,
        area,
        Shear::NONE,
        &mut scratch.overlapping,
    );
    scratch.prepared = Some((index, Prepared::Candidates));
    let element = &frame.resolved[index as usize];
    if scratch.grid.alone && catches_anywhere(element) {
        return 0.0 >= threshold;
    }
    scratch.grid.prepare_pick(frame, index);
    scratch.prepared = Some((index, Prepared::Picked));
    if let Some(covered) = fast_coverage(element, area, threshold, &scratch.grid.pick_table) {
        return covered;
    }
    scratch
        .grid
        .build_cells_from_pick_table(frame, index, area, Shear::NONE);
    scratch.prepared = Some((index, Prepared::Cells));
    let columns = scratch.grid.xs.len() - 1;
    let rows = scratch.grid.ys.len() - 1;
    scratch.centre_state.clear();
    scratch.centre_state.resize(columns * rows, 1);
    scratch.cells.clear();
    let inside = inside_cells(&scratch.grid, element, |cell_idx, point, area| {
        scratch.centre_state[cell_idx] = 0;
        scratch.cells.push((cell_idx, point, area));
    });
    if inside <= 0.0 {
        return 0.0 >= threshold;
    }
    let blocked_limit = (threshold + 1e-6) * inside;
    let mut open = 0.0_f32;
    let mut blocked = 0.0_f32;
    if scratch.grid.pick_table.can_fast_path() {
        scratch.centre_valid = true;
        let mut last_blocker = None;
        for &(cell_idx, point, area) in &scratch.cells {
            if scratch
                .grid
                .pick_table
                .target_reached_inside(point, &mut last_blocker)
            {
                scratch.centre_state[cell_idx] = 2;
                open += area;
                if 1.0 - open / inside < threshold {
                    return false;
                }
            } else {
                scratch.centre_state[cell_idx] = 1;
                blocked += area;
                if blocked >= blocked_limit {
                    return true;
                }
            }
        }
        return true;
    }
    scratch.centre_valid = true;
    for &(cell_idx, point, area) in &scratch.cells {
        let picked = scratch.grid.pick_table.pick(point);
        if picked.is_some_and(|at| is_within(frame, redirect(frame, point, at), index)) {
            scratch.centre_state[cell_idx] = 2;
            open += area;
            if 1.0 - open / inside < threshold {
                return false;
            }
        } else {
            scratch.centre_state[cell_idx] = 1;
            blocked += area;
            if blocked >= blocked_limit {
                return true;
            }
        }
    }
    true
}

/// Decides `covered_at_least` in O(1) from the specialized pick table when the result is
/// unambiguous without cutting a cell grid.
fn fast_coverage(
    element: &kit_frame::frame::Resolved,
    area: kit_ui::input::Rect,
    threshold: f32,
    pick_table: &kit_frame::frame::picking::PickTable,
) -> Option<bool> {
    if pick_table.target_unblocked() {
        return Some(0.0 >= threshold);
    }
    if area.width <= 0.0 || area.height <= 0.0 {
        return None;
    }
    let area_corners = [
        Vec2::new(area.x, area.y),
        Vec2::new(area.right(), area.y),
        Vec2::new(area.right(), area.bottom()),
        Vec2::new(area.x, area.bottom()),
    ];
    if pick_table.single_blocker_covers(element.corners)
        || pick_table.single_blocker_covers(area_corners)
    {
        let centre = area.centre();
        if within(element, centre) {
            return Some(1.0 >= threshold);
        }
    }
    // Conservative O(1) area bounds when `element` is unclipped. The 0.05 margin keeps
    // discrete cell-centre sampling at the boundary from ever disagreeing with the fast path.
    let unclipped = element.clip.is_none_or(|clip| {
        let b = super::bounds(element);
        clip.x <= b.x && clip.y <= b.y && clip.right() >= b.right() && clip.bottom() >= b.bottom()
    });
    if !unclipped || !pick_table.can_fast_path() {
        return None;
    }
    let c = element.corners;
    let elem_area = f32::midpoint(
        (c[1] - c[0]).perp_dot(c[2] - c[0]).abs(),
        (c[2] - c[0]).perp_dot(c[3] - c[0]).abs(),
    );
    if elem_area <= 0.0 {
        return None;
    }
    if threshold > 0.05
        && pick_table.max_blocker_overlap_area(area) < (threshold - 0.05) * elem_area
    {
        return Some(false);
    }
    let single = pick_table.max_single_blocker_area(area);
    let max_uncovered = (area.width * area.height - single).max(0.0);
    if threshold < 0.95 && max_uncovered < (1.0 - threshold - 0.05) * elem_area {
        return Some(true);
    }
    None
}
