//! Where a card let go over a tray lands.

use glam::Vec2;
use vellum_protocol::protocol::ObjectId;

use kit_ui::input::Size;

use super::put_back::library_at;
use super::{Held, TrayArrangement, TrayKind, TraySpace, laid_out, scry, stage_of};

/// Where the card `carried` let go at `point`, in logical points of a window `size`, lands in
/// `held` laid out in `space`, as the web's `landing`: the index of the pile whose box the point
/// is in, and before which of that pile's cards, counting those whose middle lies left of the
/// point (the pile's length for its end). On the library of a put-back it lands in the place of
/// the library's column nearest to the point (`library_at`). None outside every box, and in a
/// tray of one pile or a fan, which have no order to give.
#[must_use]
pub fn landing(
    held: &Held,
    space: TraySpace,
    size: Size,
    point: Vec2,
    carried: ObjectId,
) -> Option<(usize, usize)> {
    let (per_point, _) = stage_of(&space, size);
    laid_out(held, space, size)
        .into_arrangement(per_point)
        .landing(held, point, carried)
}

impl TrayArrangement {
    pub(in crate::table) fn pile_at(&self, point: Vec2) -> Option<usize> {
        self.boxes.iter().position(|area| {
            area.width > 0.0
                && area.height > 0.0
                && (area.x..=area.right()).contains(&point.x)
                && (area.y..=area.bottom()).contains(&point.y)
        })
    }

    pub fn landing(&self, held: &Held, point: Vec2, carried: ObjectId) -> Option<(usize, usize)> {
        let pile = self.pile_at(point)?;
        let view = &self.grids[pile].view;
        let viewport = view.region();
        if viewport.width <= 0.0 || viewport.height <= 0.0 {
            return None;
        }
        if held.kind == TrayKind::Scry {
            let x = view.content_point(point).x;
            return Some(scry::landing(held, &self.row, x, carried));
        }
        let at = if let (0, Some(library), TrayKind::PutBack) = (pile, self.library, &held.kind) {
            library_at(
                &held.piles[0],
                &self.column,
                library,
                view.content_point(point),
                carried,
            )
        } else {
            view.insertion_at(point)
        };
        Some((pile, at))
    }
}
