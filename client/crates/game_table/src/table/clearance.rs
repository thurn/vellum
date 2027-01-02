//! Battlefield row regions cropped around the stack, each player's life total and the shared
//! piles.

use game_art::art::orb;
use glam::{Vec2, Vec3};
use kit_base::geometry::Rect;
use kit_base::tokens::size;
use kit_scene::hit::CELL;
use vellum_protocol::protocol::{RowName, Side};

use super::{Camera, Layout, RowArea};

/// The area of the battlefield row `row` on `side`'s half of the table, and its height on the
/// table. As the web interface ends the permanents' rows left of the stack (`ROOM.end` in
/// `ui/src/game/tableRows.ts`), a row that the stack's band of the screen covers so far that its
/// cards keep no uncovered strip the reachable check's square high above or below it ends a
/// `layout.gap` left of the stack cascade's reserved rectangle. The reservation is
/// also present when the stack is empty, so casting a spell does not move the row, and a
/// creatures' row the cut shortens is shortened as much at its left, so it stays centred. A row
/// keeps its whole area if it has room above or below the stack, or if the cut would leave
/// too little room for a tapped card. On the desktop a row below the stack ends left of the
/// column the prompt dock rises in, by the same rule. The two parts of the back row also end
/// clear of their player's life total and its step stops, and a back row that those cuts leave no
/// room to do so keeps the room the stack and dock cut instead. On a shared-deck table every row
/// starts clear of the shared piles. On a phone the opponent's lands can reach into the
/// graveyard when the top safe inset is deep. Only that row gives up room beside the piles.
pub fn row_area((layout, camera): (&Layout, &Camera), side: Side, row: RowName) -> (RowArea, f32) {
    // The desktop layout fitted to a window has each side's rows where the web interface draws
    // them, already clear of the stack's column and the life orbs (`ROOM` and `ROWS` in
    // `ui/src/game/tableRows.ts`).
    if let Some(fitted) = &layout.region(side).fitted {
        let area = fitted.rows[super::place::row_index(row)].area;
        return (area, area.y);
    }
    // A row the stack's cut leaves no room to start clear of the life orb and its step stops
    // keeps the room the stack's reservation takes instead: the reservation reaches only a few
    // points into the row's band, and a card standing on the stops has no press that reaches it.
    let mut cleared = None;
    for cut in [true, false] {
        let (area, y) = left_of_stack((layout, camera), side, row, cut);
        let area = inside_battlefield((layout, camera), row, (area, y));
        let (area, fits) = clear_of_life((layout, camera), side, row, (area, y));
        cleared = Some((area, y));
        if fits {
            break;
        }
    }
    let (area, y) = cleared.expect("the loop runs at least once");
    let area = right_of_piles((layout, camera), (side, row), (area, y));
    (right_of_speed((layout, camera), side, (area, y)), y)
}

/// `area`, a row at height `y` on the table, cut to the battlefield the camera was fitted in
/// (`Layout::camera_area`), a `layout.gap` inside each edge. The compact landscape layout gives
/// wider windows more room in each row by extending its rows to the battlefield's edges. A
/// layout fitted to the whole window keeps its rows' areas. Both players' back rows also keep
/// `Layout::dock_room` free at the right, where the prompt's buttons stack under the stack's
/// column, so that the right side of the battlefield is free from top to bottom, and
/// `Layout::pile_room` at the left, beside the piles. The creatures' rows keep
/// `Layout::phase_room`, beside the phase icon.
fn inside_battlefield(
    (layout, camera): (&Layout, &Camera),
    row: RowName,
    (area, y): (RowArea, f32),
) -> RowArea {
    let Some(mut field) = layout.camera_area else {
        return area;
    };
    if row == RowName::Creatures {
        field.x += layout.phase_room;
        field.width -= layout.phase_room;
    } else {
        let pile_room = room_beside_piles(layout, camera);
        field.x += pile_room;
        field.width -= pile_room + layout.dock_room;
    }
    // Along a line of the table at one height, a point's place across the screen is linear in
    // its x. A card's edge runs the length of an untapped card, and of its two ends the one
    // further out on screen meets the battlefield's edge first.
    let reach = camera.data.card.height / 2.0;
    let across = |screen_x: f32| {
        [-reach, reach].map(|along| {
            let point = Vec3::new(0.0, y + along, 0.0);
            (screen_x - camera.to_screen(point).x) / camera.points_per_millimetre(point)
        })
    };
    let [near, far] = across(field.x);
    let left = near.max(far) + layout.gap;
    let [near, far] = across(field.right());
    let right = near.min(far) - layout.gap;
    if right - left < camera.data.card.height {
        return area;
    }
    RowArea {
        left: area.left.max(left),
        right: area.right.min(right),
        ..area
    }
}

/// `Layout::pile_room`, and in a game with Attractions the way on to their junkyard, the last pile.
fn room_beside_piles(layout: &Layout, camera: &Camera) -> f32 {
    let Some(past_ante) = layout.attraction_piles.filter(|_| layout.pile_room > 0.0) else {
        return layout.pile_room;
    };
    // The piles' places are in normalized device coordinates, 2 from edge to edge.
    let [_, second, third] = layout.region(Side::YOU).piles;
    let step = (third.x - second.x) * camera.window.size.width / 2.0;
    layout.pile_room + step * (layout.junkyard_place() + past_ante)
}

/// Reserve the shared column, or the opponent's library and graveyard on a phone. Test the
/// largest land the row can draw so that tapping a land never moves the row. Landscape already
/// reserves the pile column in `inside_battlefield`.
fn right_of_piles(
    (layout, camera): (&Layout, &Camera),
    (side, row): (Side, RowName),
    (area, y): (RowArea, f32),
) -> RowArea {
    if layout.shape.is_shared() {
        return right_of(
            (layout, camera),
            (area, y),
            layout.shared_piles_bounds(camera),
            1.0,
        );
    }
    if layout.bands.is_none()
        || layout.pile_room > 0.0
        || side == Side::YOU
        || row != RowName::Lands
    {
        return area;
    }
    let region = layout.region(side);
    let piles = piles_bounds(camera, &region.piles[..2], region.pile_scale);
    let scale = layout.row_zoom.map_or(1.0, |zoom| zoom.lands_most.min(1.0));
    right_of((layout, camera), (area, y), piles, scale)
}

/// `area`, a row of `side`'s at height `y` on the table, started a `layout.gap` right of the
/// tile with their speed where the row's band of the screen meets the tile's. Every tile's place
/// is kept clear once any player has a speed, so that the rows move once in a game, and a game
/// without speed keeps its rows' areas.
fn right_of_speed(
    (layout, camera): (&Layout, &Camera),
    side: Side,
    (area, y): (RowArea, f32),
) -> RowArea {
    let Some(data) = layout.speed.filter(|_| layout.shows_speed) else {
        return area;
    };
    let region = layout.region(side);
    let left = (layout.regions.len() > 2).then(|| region.screen_edges(camera).0);
    let tile = crate::profiles::speed_tile(data, camera.window, region.anchor.life, left);
    right_of((layout, camera), (area, y), tile, 1.0)
}

/// `area`, a row at height `y` on the table, started a `layout.gap` right of `column`, a box of
/// the screen, where the row's band of the screen meets the box's. The row keeps room for one
/// tapped card.
fn right_of(
    (layout, camera): (&Layout, &Camera),
    (area, y): (RowArea, f32),
    column: Rect,
    scale: f32,
) -> RowArea {
    let card = camera.data.card;
    let (right, top, bottom) = (column.right(), column.y, column.bottom());
    // The band a tapped card of the row lies across or an untapped one stands across, the
    // taller of the two.
    let reach = card.height.max(card.width) * scale / 2.0;
    let height = |along: f32| camera.to_screen(Vec3::new(0.0, y + along, 0.0)).y;
    let (near, far) = (height(-reach), height(reach));
    if near.max(far) < top || near.min(far) > bottom {
        return area;
    }
    // Along a line of the table at one height, a point's place across the screen is linear in
    // its x. Of the two ends of a card's left edge, the one further left on screen meets the
    // column first.
    let left = [-reach, reach]
        .map(|along| {
            let point = Vec3::new(0.0, y + along, 0.0);
            (right - camera.to_screen(point).x) / camera.points_per_millimetre(point)
        })
        .into_iter()
        .fold(f32::NEG_INFINITY, f32::max);
    RowArea {
        left: area
            .left
            .max(left + layout.gap)
            .min(area.right - card.height),
        ..area
    }
}

/// `area`, the lands' or other permanents' part of `side`'s back row at height `y` on the table,
/// ended clear of `side`'s life orb and the step stops about it where the row's band of the
/// screen meets the orb's, as the web interface ends the lands left of the stops and starts the
/// other permanents right of them (`ROWS` in `ui/src/game/tableRows.ts`). The orb and stops
/// stand at a fixed place on the screen while the table's rows scale with the window, so on a
/// window the rows' table limits alone would run the lands and a planeswalker under the orb.
/// The creatures' row and a row clear of the orb's height keep their area. The second value is
/// false where the row's area left no room for one card clear of the orb.
fn clear_of_life(
    (layout, camera): (&Layout, &Camera),
    side: Side,
    row: RowName,
    (area, y): (RowArea, f32),
) -> (RowArea, bool) {
    let banded = layout.bands.is_some();
    if row == RowName::Creatures || (banded && side == Side::OPPONENT) {
        return (area, true);
    }
    let anchor = layout.region(side).anchor.life;
    let life = camera.window.size.screen(anchor);
    let scale = layout.play.life.orb_scale;
    let (half_width, half_height) = if banded {
        (orb::ART[2] * scale / 2.0, orb::ART[3] * scale / 2.0)
    } else {
        // A region too narrow for its back row beside the stops stands them above the orb.
        let stops = if layout.region(side).stops_above {
            0.0
        } else {
            size::STEPS_WIDTH
        };
        (
            (size::ORB_WIDTH * scale).max(stops) / 2.0,
            size::ORB_HEIGHT * scale / 2.0,
        )
    };
    // A land on a phone can be smaller even on an empty board. Its row only gives up room
    // when a card at that maximum size intrudes into the orb's band.
    let card_scale = if banded && row == RowName::Lands {
        layout.row_zoom.map_or(1.0, |zoom| zoom.lands_most.min(1.0))
    } else {
        1.0
    };
    let extent = camera.data.card.height / 2.0 * card_scale;
    let height = |along: f32| camera.to_screen(Vec3::new(0.0, y + along, 0.0)).y;
    let (near, far) = (height(-extent), height(extent));
    if near.max(far) < life.y - half_height || near.min(far) > life.y + half_height {
        return (area, true);
    }
    // Of the two ends of the card's edge, the one nearer the orb meets it first.
    let table_x = |screen_x: f32| {
        [-extent, extent].map(|along| {
            let point = Vec3::new(0.0, y + along, 0.0);
            (screen_x - camera.to_screen(point).x) / camera.points_per_millimetre(point)
        })
    };
    let mut area = area;
    // Whether the row keeps room for one card clear of the orb.
    let fits;
    if row == RowName::Lands {
        let [a, b] = table_x(life.x - half_width - layout.life_clearance);
        let end = area.right.min(a.min(b));
        let least = if banded {
            camera.data.card.width * card_scale
        } else {
            camera.data.card.height
        };
        fits = end >= area.left + least;
        if banded && !fits {
            area.left = (end - least).min(area.left);
            area.right = end;
        } else {
            area.right = end.max(area.left + least);
        }
    } else {
        let [a, b] = table_x(life.x + half_width + layout.life_clearance);
        let start = area.left.max(a.max(b));
        fits = start <= area.right - camera.data.card.height;
        area.left = start.min(area.right - camera.data.card.height);
    }
    (area, fits)
}

/// The area of `side`'s `row` and its height on the table, ended left of the stack as
/// `row_area` says, and then left of the desktop prompt dock's column (`dock_column`) in the
/// same way, unless `cut` is false, which keeps the row's whole area.
fn left_of_stack(
    (layout, camera): (&Layout, &Camera),
    side: Side,
    row: RowName,
    cut: bool,
) -> (RowArea, f32) {
    let region = layout.region(side);
    let area = region.row_area(match row {
        RowName::Creatures => layout.creatures,
        RowName::Lands => layout.lands,
        RowName::Others => layout.others,
    });
    let y = region.row_y(area.y);
    if !cut {
        return (area, y);
    }
    let reservations = [
        layout.stack_reservation(camera),
        dock_column(layout, camera),
    ];
    let cut = reservations
        .into_iter()
        .flatten()
        .fold(area, |cut, reserved| {
            left_of((layout, camera), (cut, y), reserved)
        });
    // Arena keeps a creatures' row centred on the table's middle line while spells are on the
    // stack (recording `sybcO8S7x6A` at 51:14 and 51:16, and `IACoyoys7w8` at 19:41.5). A
    // creatures' row the cut shortens keeps as much room left of its centre as right of it, so
    // a row too wide for that room shrinks about its centre rather than moving left. Arena's
    // stack covers the right end of a row wider still, but here every card of the row stays
    // clear of the stack, where a press reaches it.
    let cut = match cut.centre {
        Some(centre) if row == RowName::Creatures && cut.right < area.right => RowArea {
            left: cut
                .left
                .max(2.0 * centre - cut.right)
                .min(cut.right - camera.data.card.height),
            ..cut
        },
        _ => cut,
    };
    (cut, y)
}

/// The column of the screen, as its top left and bottom right corners in logical points, that
/// the desktop's prompt dock rises in: `Layout::dock_room` wide at the window's right edge, from
/// the stack's reservation down to the window's bottom. The dock stands at the bottom right and
/// grows upward with each button it holds, so a prompt with five ways to pay reaches the
/// viewer's back row, which ends below the stack. A layout fitted to a camera area keeps its
/// dock's room in `inside_battlefield` instead.
pub(super) fn dock_column(layout: &Layout, camera: &Camera) -> Option<(Vec2, Vec2)> {
    if layout.camera_area.is_some() || layout.dock_room <= 0.0 {
        return None;
    }
    let window = camera.window;
    let right = window.size.width - window.safe_area.right;
    let top = layout
        .stack_reservation(camera)
        .map_or(window.size.height / 2.0, |(_, bottom)| bottom.y);
    Some((
        Vec2::new(right - layout.dock_room, top),
        Vec2::new(right, window.size.height),
    ))
}

/// `area`, a row at height `y` on the table, ended a `layout.gap` left of `reserved`, a
/// rectangle of the screen given by its top left and bottom right corners, where the rectangle
/// covers so much of the row's band that its cards keep no uncovered strip the reachable
/// check's square high above or below it.
fn left_of(
    (layout, camera): (&Layout, &Camera),
    (area, y): (RowArea, f32),
    (reserved_min, reserved_max): (Vec2, Vec2),
) -> RowArea {
    // The band a tapped card of the row lies across, the narrower of its two.
    let height = |along: f32| camera.to_screen(Vec3::new(0.0, y + along, 0.0)).y;
    let (near, far) = (
        height(-camera.data.card.width / 2.0),
        height(camera.data.card.width / 2.0),
    );
    let uncovered = (reserved_min.y - near.min(far)).max(near.max(far) - reserved_max.y);
    // The reachable check finds an uncovered square only in whole cells of its grid.
    if uncovered >= layout.target + 2.0 * CELL {
        return area;
    }
    // Along a line of the table at one height, a point's place across the screen is linear in
    // its x. A card's right edge runs the length of an untapped card, and the end of it that
    // stands further right on screen meets the reservation first.
    let right = [
        -camera.data.card.height / 2.0,
        camera.data.card.height / 2.0,
    ]
    .map(|along| {
        let point = Vec3::new(0.0, y + along, 0.0);
        (reserved_min.x - camera.to_screen(point).x) / camera.points_per_millimetre(point)
    })
    .into_iter()
    .fold(f32::INFINITY, f32::min);
    let end = right - layout.gap;
    // On a narrow window, such as the phone's portrait one, the stack's column stands over the
    // rows rather than beside them, and its reach lies left of where the row starts. Cutting
    // the row there would leave it no room, so the row keeps its whole area and the stack is
    // drawn over it.
    if end < area.left + camera.data.card.height {
        return area;
    }
    RowArea {
        right: area.right.min(end),
        ..area
    }
}

impl Layout {
    /// The box on the screen, in logical points, that the bottom cards of the three shared piles
    /// cover together. A pile's cards stand a little higher than its bottom card, so a control
    /// that keeps clear of this box keeps a small gap from it as well.
    #[must_use]
    pub fn shared_piles_bounds(&self, camera: &Camera) -> Rect {
        piles_bounds(camera, &self.shared_piles, self.shared_pile_scale)
    }
}

/// The projected bounds of the bottom cards, including their far and near edges.
fn piles_bounds(camera: &Camera, anchors: &[Vec2], scale: f32) -> Rect {
    let card = camera.data.card;
    let half = Vec2::new(card.width, card.height) * scale / 2.0;
    let corners = anchors.iter().flat_map(|&anchor| {
        let base = camera.on_table(anchor);
        [-1.0, 1.0].into_iter().flat_map(move |across: f32| {
            [-1.0, 1.0].map(|along: f32| {
                camera.to_screen((base + half * Vec2::new(across, along)).extend(0.0))
            })
        })
    });
    let (low, high) = corners.fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(low, high), corner| (low.min(corner), high.max(corner)),
    );
    Rect {
        x: low.x,
        y: low.y,
        width: high.x - low.x,
        height: high.y - low.y,
    }
}
