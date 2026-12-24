//! A player's speed (CR 702.179): a plate with the number on a black disc and, beside it, four
//! chevrons, one for each speed, which point away from the player toward the other side of the
//! table. As many are filled as the speed, counted from the tip.
//!
//! Arena puts it at the left edge of the table, on the side of its player's lands that faces the
//! middle (the opponent's `4KQXE9AfCUs` 24:36, the viewer's `LlEZQipqraI` 33:27), and so does the
//! desktop (`Profile::speed`). The phone has no room there, so the plate takes a slot of the row
//! of badges, with the chevrons in small on it. The number changes and the next chevron fills as
//! the ability that raises the speed resolves (`Show::speed_at`).

use game_table::table::{PerSide, Table};
use glam::Vec2;
use kit_base::atlas::Tier;
use kit_base::geometry::Rect;
use kit_base::geometry::plane::ScreenPlane;
use kit_base::pose::Curve;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::{Band, Draw, FrameBuilder, Role, sprites};
use kit_ui::element::{
    Align, Element, Justify, LayerDepth, Position, Presence, Shown, Timing, column, holder, row,
    text,
};
use kit_ui::widgets::icons::{
    CHEVRON_SIDE, IconId, SMALL_CHEVRON_SIDE, SPEED_DOWN, SPEED_DOWN_OUTLINED, SPEED_DOWN_SMALL,
    SPEED_UP, SPEED_UP_OUTLINED, SPEED_UP_SMALL,
};
use vellum_protocol::protocol::Side;

use super::place::badge_area;
use super::{HudIn, Shows, tip};

/// How many chevrons there are: one for each speed up to the greatest (CR 702.179e: "A player has
/// max speed if their speed is 4.").
const CHEVRONS: u8 = 4;

/// Each chevron's color, from the tip.
const COLORS: [[u8; 4]; CHEVRONS as usize] = [
    color::SPEED_1,
    color::SPEED_2,
    color::SPEED_3,
    color::SPEED_4,
];

/// Each filled chevron's name in the tree, from the tip.
const FILLED: [&str; CHEVRONS as usize] = ["speed 1", "speed 2", "speed 3", "speed 4"];

/// Each player's speed as the table shows it, 0 for none: the client hands these to the HUD
/// (`HudIn::speeds`), and builds the screen again when one changes.
#[must_use]
pub fn speeds(sides: usize, speed: impl Fn(Side) -> u8) -> PerSide<u8> {
    PerSide::from_fn(sides, speed)
}

/// `side`'s speed, 0 for none.
fn speed_of(input: &HudIn<'_>, side: Side) -> u8 {
    input.speeds.get(side).copied().unwrap_or(0)
}

/// Where each player's speed is drawn, for the ability that raises it to start from and its line
/// to end at: their tile, on the phone their plate in the row of badges, or the badge of an
/// opponent whose board the phone does not show.
#[must_use]
pub fn spots(input: &HudIn<'_>) -> PerSide<Option<Rect>> {
    PerSide::from_fn(input.speeds.len(), |side| {
        if speed_of(input, side) == 0 {
            return None;
        }
        if let Some(tile) = input.profile.speed(side) {
            return Some(tile);
        }
        match input.pager {
            Some(pager) if side != Side::YOU => pager.badges.get(side).copied(),
            _ => badge_area(input, side, super::before_speed(input, side)).map(|(area, _)| area),
        }
    })
}

/// Whether `side`'s speed is a plate in their row of badges: on a phone, for a player whose badge
/// is not in the pager's strip.
pub(super) fn in_row(input: &HudIn<'_>, side: Side) -> bool {
    speed_of(input, side) > 0
        && input.profile.speed(side).is_none()
        && (side == Side::YOU || input.pager.is_none())
}

/// The speed that `side`'s badge in the phone pager's strip shows, in the color of the last
/// chevron it fills.
#[must_use]
pub fn on_pager(input: &HudIn<'_>, side: Side) -> Option<(u8, [u8; 4])> {
    let speed = speed_of(input, side).min(CHEVRONS);
    let last = usize::from(speed.checked_sub(1)?);
    Some((speed, COLORS[last]))
}

/// Each player's tile at the table's left edge, with its tip, on a layout that has them.
pub(super) fn tiles(input: &HudIn<'_>) -> Vec<Element> {
    (input.speeds.iter())
        .filter(|&(_, &speed)| speed > 0)
        .filter_map(|(side, &speed)| Some(tile(input, side, speed, input.profile.speed(side)?)))
        .flatten()
        .collect()
}

fn tile(input: &HudIn<'_>, side: Side, speed: u8, area: Rect) -> [Element; 2] {
    let tuning = input.data.flat.badge;
    let name = super::owned(input, Shows::Speed(speed), "Speed", side);
    let disc = Element::new(Role::Region)
        .width(size::SPEED_DISC)
        .height(size::SPEED_DISC)
        .radius(size::SPEED_DISC / 2.0)
        .background(color::SPEED_DISC)
        .border((color::METAL, size::MENU_BORDER))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .passes(true)
        .child(
            text(&speed.to_string())
                .style(type_style::SPEED)
                .color(color::TEXT)
                .passes(true),
        );
    let plate = Element::new(Role::Region)
        .width(size::SPEED_PLATE_WIDTH)
        .height(area.height)
        .radius(size::TIP_RADIUS)
        .background(color::TIP)
        .border((color::METAL, size::MENU_BORDER))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .passes(true)
        .child(disc);
    let mut tile = row()
        .name(&name)
        .gap(space::S)
        .align_items(Align::Center)
        .width(area.width)
        .height(area.height)
        .position(Position::Absolute)
        .inset([Some(area.y), None, None, Some(area.x)])
        .enter(Presence {
            opacity: Some(0.0),
            scale: Some(tuning.appear_scale),
            ..Presence::new(Timing::new(tuning.appear_ms, 0.0, Curve::EASE_OUT))
        })
        .passes(false)
        .child(plate)
        .child(chevrons(input, side, speed, false));
    tile.role = Role::Region;
    tile.layer_depth = LayerDepth::AboveCards;
    [tile, tip(input, &name, "Speed", side)]
}

/// What a plate in the phone's row of badges holds: the number and the chevrons in small.
pub(super) fn small(input: &HudIn<'_>, side: Side, speed: u8, plate: Element) -> Element {
    plate
        .child(
            text(&speed.to_string())
                .style(type_style::BUTTON)
                .color(color::TEXT)
                .passes(true),
        )
        .child(chevrons(input, side, speed, true))
}

/// The chevrons from the top down. The viewer's point up, so their tip is the top one, and an
/// opponent's across the table point down. A chevron that fills arrives large and clear and
/// settles, one flash; one that empties is gone at once.
fn chevrons(input: &HudIn<'_>, side: Side, speed: u8, small: bool) -> Element {
    let up = points_up(input, side);
    let (icon_side, step) = if small {
        (SMALL_CHEVRON_SIDE, size::SMALL_SPEED_CHEVRON_STEP)
    } else {
        (CHEVRON_SIDE, size::SPEED_CHEVRON_STEP)
    };
    let tuning = input.data.flat.badge;
    column().passes(true).children((0..CHEVRONS).map(|at| {
        let from_tip = if up { at } else { CHEVRONS - 1 - at };
        let filled = from_tip < speed;
        let mark = |icon: IconId, tint: [u8; 4]| {
            let mut mark = Element::new(Role::Region)
                .width(f32::from(icon_side))
                .height(step)
                .color(tint)
                .position(Position::Absolute)
                .inset([Some(0.0), None, None, Some(0.0)])
                .passes(true);
            mark.shows = Some(Shown::Icon(icon, icon_side));
            mark
        };
        let outline = match (small, up) {
            (false, true) => SPEED_UP_OUTLINED,
            (false, false) => SPEED_DOWN_OUTLINED,
            (true, true) => SPEED_UP_SMALL,
            (true, false) => SPEED_DOWN_SMALL,
        };
        let fill = match (small, up) {
            (false, true) => SPEED_UP,
            (false, false) => SPEED_DOWN,
            _ => outline,
        };
        holder()
            .width(f32::from(icon_side))
            .height(step)
            .passes(true)
            .child(mark(outline, color::SPEED_EMPTY))
            .children(filled.then(|| {
                mark(fill, COLORS[usize::from(from_tip)])
                    .name(FILLED[usize::from(from_tip)])
                    .enter(Presence {
                        opacity: Some(0.0),
                        scale: Some(input.data.flat.speed.flash_scale),
                        ..Presence::new(Timing::new(tuning.appear_ms, 0.0, Curve::EASE_OUT))
                    })
            }))
    }))
}

/// Whether `side`'s chevrons point up the screen: the viewer's, and those of an opponent who sits
/// along the bottom edge of a table of more than two players.
fn points_up(input: &HudIn<'_>, side: Side) -> bool {
    side == Side::YOU
        || (input.pager.is_none()
            && input.profile.player_centre(side).y > input.window.size.height / 2.0)
}

/// Writes the pulse behind the filled chevrons of each tile: a glow that runs from the last
/// filled one to the tip, over and over. Baseline graphics and reduced motion have none.
pub fn write_pulse(
    table: &Table,
    plane: &ScreenPlane,
    speeds: PerSide<u8>,
    now: u64,
    builder: &mut FrameBuilder<'_>,
) {
    if builder.tier() != Tier::Enhanced || builder.reduced_motion() {
        return;
    }
    let tuning = table.data().flat.speed;
    let (profile, middle) = (table.profile(), table.camera().window.size.height / 2.0);
    for (side, &speed) in speeds.iter().filter(|&(_, &speed)| speed > 0) {
        let Some(tile) = profile.speed(side) else {
            continue;
        };
        let up = profile.player_centre(side).y > middle;
        let step = size::SPEED_CHEVRON_STEP;
        let centre = Vec2::new(
            tile.right() - size::SPEED_CHEVRONS_WIDTH / 2.0,
            tile.y + tile.height / 2.0,
        );
        let filled = speed.min(CHEVRONS);
        #[expect(
            clippy::cast_precision_loss,
            reason = "the clock wraps, and a pulse needs only its first digits"
        )]
        let phase = (now as f64 / 1e6 / f64::from(tuning.pulse_ms)).fract() as f32;
        for from_tip in 0..filled {
            // The chevron furthest from the tip is lit first.
            let turn = f32::from(filled - 1 - from_tip) / f32::from(CHEVRONS);
            let along = (phase - turn).rem_euclid(1.0) / tuning.pulse_lit;
            if along >= 1.0 {
                continue;
            }
            let level = (along * std::f32::consts::PI).sin();
            let below = f32::from(from_tip) - f32::from(CHEVRONS - 1) / 2.0;
            let at = centre + Vec2::Y * below * step * if up { 1.0 } else { -1.0 };
            let extent = Vec2::new(
                size::SPEED_CHEVRONS_WIDTH * tuning.pulse_width,
                step * tuning.pulse_height,
            );
            let [red, green, blue, _] = COLORS[usize::from(from_tip)];
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a share of a byte, from 0 to 255"
            )]
            let alpha = (f32::from(u8::MAX) * tuning.pulse_opacity * level).round() as u8;
            let rect = Rect {
                x: at.x - extent.x / 2.0,
                y: at.y - extent.y / 2.0,
                width: extent.x,
                height: extent.y,
            };
            let tint = [red, green, blue, alpha];
            let glow = Draw::glow(plane.layer_transform(rect), tint, sprites::DISC, 0.0);
            builder.draw_tier_only(Band::Glows, glow);
        }
        builder.animate_ambient();
    }
}
