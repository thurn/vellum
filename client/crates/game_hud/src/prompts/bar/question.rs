//! The desktop question dock, sized and placed in Vellum web's stage coordinates.

use super::captioned_dock;
use crate::hud::HudIn;
use crate::hud::players::face_centre;
use game_table::profiles::Profile;
use game_table::words::Words;
use glam::{Vec2, Vec3};
use kit_base::data::profiles::{Piece, SlotName};
use kit_base::geometry::{Rect, Window};
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_space::camera::Camera;
use kit_text::text::TypeStyle;
use kit_ui::element::{Anchor, Element, Justify, TextAlign, column, row, text};
use kit_ui::layout::{DOCK_BOTTOM, DOCK_RIGHT};
use vellum_protocol::prompt::PromptView;
use vellum_protocol::protocol::Side;

/// The length in characters over which a question takes the compact type at the standard font
/// scale. At a larger font scale each character takes proportionally more room, so
/// `is_long_question` counts a character as that many.
const LONG_QUESTION: usize = 40;

/// Whether a question of `title_length` characters is long enough, at `font_scale`, to take the
/// compact type and extend left of the dock, so that it wraps to fewer lines and the dock does
/// not grow tall enough to cover the permanents above it.
pub(super) fn is_long_question(title_length: usize, font_scale: f32) -> bool {
    title_length as f32 * font_scale.max(1.0) > LONG_QUESTION as f32
}

/// The question wraps above the standard-width dock. Long questions extend to its left.
pub(super) fn question_title(asks: &str, long: bool, input: &HudIn) -> Element {
    // PromptBar.tsx uses the length of the session's title to choose the narrowly spaced type.
    let (style, mut extension) = if long {
        (
            type_style::LONG_QUESTION_TITLE,
            size::LONG_QUESTION_EXTENSION,
        )
    } else {
        (type_style::TITLE, 0.0)
    };
    // The extension reaches left of the dock, so on a table of more than two players it can
    // cover another player's life total in the bottom row. Shorten it to stop short of what
    // `stops_right` keeps clear; the title then wraps onto more lines.
    let window = input.profile.window();
    if window.size.height >= size::SHORT_WINDOW_HEIGHT
        && let Some(stops_right) = stops_right(input.profile, input.your_counters_right)
    {
        let dock_left = window.size.width - DOCK_RIGHT - size::BUTTON_WIDTH;
        extension = extension.min((dock_left - stops_right - space::M).max(0.0));
    }
    text(asks)
        .style(style)
        .width(size::BUTTON_WIDTH + extension)
        .text_align(TextAlign::Center)
        .color(color::QUESTION_TITLE)
        .margin([0.0, 0.0, size::QUESTION_TITLE_GAP, -extension])
        .passes(true)
        // The two wider web shadows fill the glyph atlas at Retina scale and leave
        // no room for the question, buttons and reporter text.
        .drop_shadow(shadow::QUESTION_TITLE.to_vec())
}

pub(super) fn bar_column(input: &HudIn) -> Element {
    let profile = input.profile;
    let mut dock = captioned_dock();
    if let Some(slot) = profile.slot(SlotName::PromptBar) {
        let bounds = slot.rect;
        let window = profile.window();
        let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
        if scale < 1.0 {
            let corner_x = bounds.right() + DOCK_RIGHT * (1.0 - scale);
            let width = if let Some(stops_right) = stops_right(profile, input.your_counters_right) {
                let available = (corner_x - stops_right - space::M) / scale;
                bounds.width.min(available.max(size::BUTTON_WIDTH))
            } else {
                bounds.width
            };
            return dock.max_width(width);
        }
        let root_right = window.size.width - window.safe_area.right - DOCK_RIGHT;
        let root_bottom = window.size.height - window.safe_area.bottom - DOCK_BOTTOM;
        let left = bounds.right() - root_right;
        let top = bounds.bottom() - root_bottom;
        // Keep the column in the root's flex layout so its title wraps with the buttons.
        // The desktop's phase stops stay beside the life total even when a smaller window
        // brings them close to the action dock. Wrap the dock before it reaches those stops.
        let width = if let Some(stops_right) = stops_right(profile, input.your_counters_right) {
            bounds
                .width
                .min((bounds.right() - stops_right - space::M).max(size::BUTTON_WIDTH))
        } else {
            bounds.width
        };
        dock = dock
            .max_width(width)
            .inset([Some(top), None, None, Some(left)]);
    }
    dock
}

/// How far the band behind a question reaches past its words, above and below and at each side.
/// The band fades out toward its edges, so its ends need the most room.
const BAND_REACH: (f32, f32) = (space::M, DOCK_RIGHT);

/// Keeps the dock's `words`, its question or subtitle, off the back row of permanents beside it.
/// `below` is the height of the dock's controls under them, at the dock's own scale.
///
/// A question of one line is wider than the buttons, so it reached left over a permanent at the
/// row's right end, with nothing behind its letters. It wraps in the room right of the row
/// instead, with a gap before the row where there is room for one. Where the row leaves less
/// room than a button's width, the words stand over the row and take the dark band that a
/// question written across the table has.
///
/// The words stand at the dock's right edge. The stepper of an X makes the dock wider than the
/// room beside the row, and words at the dock's left edge lay over the row there.
pub(super) fn clear_back_row(mut words: Element, below: f32, input: &HudIn) -> Element {
    let profile = input.profile;
    let Some((row_right, slot)) = input.back_row_right.zip(profile.slot(SlotName::PromptBar))
    else {
        return words;
    };
    let window = profile.window();
    let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
    let (row_top, row_bottom) = back_row(profile, input.window);
    let line = type_style::TITLE.size * type_style::TITLE.line_height * input.font_scale;
    let bottom = dock_foot(profile, slot.rect) - below * scale;
    // Judged as if the words took two lines, since a question that just clears the row on one
    // line may wrap.
    if bottom <= row_top || bottom - 2.0 * line * scale >= row_bottom {
        return words;
    }
    // A short window's dock is scaled about a corner nearer the window's edge.
    let right = slot.rect.right() + DOCK_RIGHT * (1.0 - scale);
    let room = (right - row_right) / scale;
    let width = (room - space::M / scale).max(size::BUTTON_WIDTH);
    if let Some(fixed) = words.style.width.filter(|&fixed| fixed > width) {
        // A long question reaches left of the dock by a negative margin.
        words.style.margin[3] = (words.style.margin[3] + fixed - width).min(0.0);
        words.style.width = Some(width);
    } else if words.style.width.is_none() {
        words.style.max_width = Some(width.min(size::DOCK_MAX_WIDTH));
    }
    // Words with no width of their own take the dock's, up to that limit, and are centred in it.
    words = if words.style.width.is_some() {
        words.shrink(0.0)
    } else {
        words.grow(1.0)
    };
    let at_right = |words| row().justify_content(Justify::End).child(words);
    if room >= size::BUTTON_WIDTH {
        return at_right(words);
    }
    let (tall, wide) = BAND_REACH;
    words.style.padding = [tall, wide, tall, wide];
    // The band takes no room in the dock, so the words stay where they would be without it.
    for (margin, reach) in words.style.margin.iter_mut().zip([tall, wide, tall, wide]) {
        *margin -= reach;
    }
    for limit in [&mut words.style.width, &mut words.style.max_width] {
        *limit = limit.map(|limit| limit + 2.0 * wide);
    }
    at_right(words.background_image(vec![gradient::PROMPT_HEADING_BAND]))
}

/// The gap between the dock's rows: `space::M`, or less where a dock with that gap would put its
/// words over the front card of the stack, down to `space::S`. `controls` is the height of the
/// dock's buttons and controls without the gaps between them, `gaps` counts the gaps in the dock,
/// and `words` holds the size of each line of words above the controls.
///
/// At 1180x820, "Select Cost" and the line under it stood over two buttons and a row of cost
/// symbols, and the title covered the foot of the Dismember it asked about.
pub(super) fn row_gap(controls: f32, gaps: usize, words: &[TypeStyle], input: &HudIn) -> f32 {
    let profile = input.profile;
    let Some((card, slot)) =
        super::heading::front_of_stack(input).zip(profile.slot(SlotName::PromptBar))
    else {
        return space::M;
    };
    if words.is_empty() || gaps == 0 || slot.rect.right() <= card.x {
        return space::M;
    }
    let scale = (profile.window().size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
    let lines: f32 = (words.iter())
        .map(|style| style.size * style.line_height * input.font_scale)
        .sum();
    // The asking card is drawn a few points past its stack place, so the words stand clear of it.
    let room = (dock_foot(profile, slot.rect) - card.bottom() - space::S) / scale;
    ((room - lines - controls) / gaps as f32).clamp(space::S, space::M)
}

/// The top and bottom of the viewer's back row of permanents, their lands, planeswalkers and
/// other noncreature permanents, in window points, as the table's camera projects it.
#[must_use]
pub fn back_row(profile: Profile, window: Window) -> (f32, f32) {
    let camera = profile.layout().fit(window);
    back_row_with(profile, &camera)
}

/// [`back_row`] using an already fitted `camera`.
#[must_use]
pub fn back_row_with(profile: Profile, camera: &Camera) -> (f32, f32) {
    let table = &profile.data().table;
    let half = table.camera.card.height / 2.0;
    let on_screen = |y: f32| camera.to_screen(Vec3::new(0.0, y, 0.0)).y;
    let (one, other) = (
        on_screen(table.others.y + half),
        on_screen(table.others.y - half),
    );
    (one.min(other), one.max(other))
}

/// The bottom of the dock in the corner of the window, for the profile's dock slot `bounds`.
fn dock_foot(profile: Profile, bounds: Rect) -> f32 {
    let window = profile.window();
    let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
    if scale >= 1.0 {
        return window.size.height - window.safe_area.bottom - DOCK_BOTTOM;
    }
    let t = ((size::SHORT_WINDOW_HEIGHT - window.size.height)
        / (size::SHORT_WINDOW_HEIGHT - size::MIN_WINDOW_HEIGHT))
        .clamp(0.0, 1.0);
    bounds.bottom() + DOCK_BOTTOM - (DOCK_BOTTOM * scale - t * size::SHORT_DOCK_BOTTOM_TIGHTEN)
}

/// On short windows (< `size::SHORT_WINDOW_HEIGHT`), wraps `dock` in an unscaled holder so
/// the dock itself scales down into the bottom-right corner without pulling or scaling any
/// anchored prompt controls (such as divide steppers or pile overlays) later added as siblings.
pub(super) fn scale_short_dock(dock: Element, profile: Profile) -> Element {
    scale_dock_above(dock, profile, 0.0, 1.0)
}

/// `scale_short_dock` for a dock of `buttons` stacked buttons, under a title if `titled`, which stands above the viewer's back
/// row of permanents where its corner place would cover them. On a short window the five
/// buttons of a payment with many ways to pay reached up over that row, and a permanent under
/// them had no area left to press. The row's edges come from the table's camera, so the dock
/// does not depend on a placement scene, which the desktop profile does not build. A dock that
/// does not reach the row stays in its corner.
///
/// A dock too tall to stand below the front card of the stack is drawn smaller, about its
/// bottom-right corner. At 1440x900 the question of Expedition Map's activation stood over
/// Cancel and three ways to pay, and "Pay {1}." covered the Expedition Map that asked. With
/// four ways to pay at the largest font, the dock at its least size still reached over the card,
/// so its rows also close up, down to `space::S`.
pub(super) fn scale_short_dock_clear(
    mut dock: Element,
    profile: Profile,
    (buttons, titled): (usize, bool),
    input: &HudIn,
) -> Element {
    let Some(slot) = profile.slot(SlotName::PromptBar) else {
        return dock;
    };
    let window = profile.window();
    let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
    let bounds = slot.rect;
    // The dock's box as the corner place gives it, estimated from its row count. A title of one
    // line takes a button's height at the standard font scale, and more when text is enlarged.
    let rows = buttons + usize::from(titled);
    let taller_title = if titled {
        let line = type_style::TITLE.size * type_style::TITLE.line_height;
        line * (input.font_scale - 1.0).max(0.0)
    } else {
        0.0
    };
    let height = (rows as f32 * (size::BUTTON_HEIGHT + space::S) + taller_title) * scale;
    let foot = dock_foot(profile, bounds);
    let camera = profile.layout().fit(input.window);
    let (row_top, row_bottom) = back_row_with(profile, &camera);
    let lift = if foot > row_top && foot - height < row_bottom {
        foot - (row_top - space::S)
    } else {
        0.0
    };
    // A dock raised that far reaches the stack's column, which stands at the table's right edge.
    // There it covered the spell or ability the prompt asked about and left it no area to press.
    // It rises only to stand just below the column. With nothing on the stack
    // the column is empty, and on a 1024x640 window keeping below it left the dock over the
    // back row again, so an empty stack does not hold the dock down.
    let stacked = [input.view, input.played]
        .into_iter()
        .flatten()
        .any(|view| view.stack_with_resolving().next().is_some());
    let mut lift = match profile.layout().stack_reservation(&camera) {
        Some((low, high)) if stacked && bounds.right() > low.x => {
            lift.min((foot - height - (high.y + space::S)).max(0.0))
        }
        _ => lift,
    };
    let mut fit = 1.0;
    if let Some(card) = super::heading::front_of_stack(input).filter(|card| bounds.right() > card.x)
    {
        // Measured with the title's own line, which is shorter than a button.
        let line = type_style::TITLE.size * type_style::TITLE.line_height * input.font_scale;
        let words = if titled {
            line + size::QUESTION_TITLE_GAP
        } else {
            0.0
        };
        let own = buttons as f32 * (size::BUTTON_HEIGHT + dock.style.gap) + words;
        let room = (foot - lift - card.bottom() - space::S) / scale;
        fit = (room / own).clamp(size::LEAST_DOCK_FIT, 1.0);
        // A dock at its least size that is still too tall closes up its rows, and if that is
        // still not enough, lowers its foot toward the window's bottom margin.
        if room < own * size::LEAST_DOCK_FIT && buttons > 0 {
            let gap = (room / size::LEAST_DOCK_FIT - words) / buttons as f32 - size::BUTTON_HEIGHT;
            dock.style.gap = gap.clamp(space::S.min(dock.style.gap), dock.style.gap);
            let tight = buttons as f32 * (size::BUTTON_HEIGHT + dock.style.gap) + words;
            let shortfall = (tight * size::LEAST_DOCK_FIT - room) * scale;
            if shortfall > 0.0 {
                let floor = window.size.height - window.safe_area.bottom - space::M;
                let drop = shortfall.min((floor - (foot - lift)).max(0.0));
                lift -= drop;
            }
        }
    }
    if window.size.height >= size::SHORT_WINDOW_HEIGHT && fit >= 1.0 {
        // A full-height window keeps the dock in the root's layout, offset from its corner.
        dock.style.inset[0] = dock.style.inset[0].map(|top| top - lift);
        return dock;
    }
    scale_dock_above(dock, profile, lift, fit)
}

/// Anchors `dock` by its bottom-right corner, `lift` above its corner place, at the short
/// window's scale times `fit`. A dock that needs no scaling stays where it is.
fn scale_dock_above(mut dock: Element, profile: Profile, lift: f32, fit: f32) -> Element {
    let Some(slot) = profile.slot(SlotName::PromptBar) else {
        return dock;
    };
    let window = profile.window();
    let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
    if scale >= 1.0 && fit >= 1.0 {
        return dock;
    }
    let bounds = slot.rect;
    let t = ((size::SHORT_WINDOW_HEIGHT - window.size.height)
        / (size::SHORT_WINDOW_HEIGHT - size::MIN_WINDOW_HEIGHT))
        .clamp(0.0, 1.0);
    let bottom_inset = DOCK_BOTTOM * scale - t * size::SHORT_DOCK_BOTTOM_TIGHTEN;
    let corner = Vec2::new(
        bounds.right() + DOCK_RIGHT * (1.0 - scale),
        bounds.bottom() + DOCK_BOTTOM - bottom_inset - lift,
    );
    // Because the scaled dock is anchored, Taffy lays it out under `MaxContent` width; give
    // unconstrained text children the dock's `max_width` so long titles wrap during measurement
    // and reserve their full multi-line height.
    if let Some(max_width) = dock.style.max_width {
        for child in &mut dock.children {
            // A question kept off the back row stands in a row that puts it at the dock's right.
            let words = if child.text.is_some() {
                Some(child)
            } else {
                child.children.iter_mut().find(|child| child.text.is_some())
            };
            if let Some(words) = words.filter(|words| words.style.width.is_none()) {
                // A band behind the words reaches past the dock by its negative margins.
                let across = max_width - words.style.margin[1] - words.style.margin[3];
                let limit = words.style.max_width.map_or(across, |own| own.min(across));
                words.style.max_width = Some(limit);
            }
        }
    }
    dock.anchor = Some(Anchor::Point(corner, Vec2::ONE));
    dock.style.inset = [None; 4];
    dock.style.scale = scale * fit;
    dock.style.scale_origin = Vec2::ONE;
    column().name("prompt").width(0.0).height(0.0).child(dock)
}

/// The right edge of what stands left of the dock in the table's bottom row, which the dock
/// keeps clear: the viewer's step stops, any counter badges beside them, and the life total of
/// each other player whose region is in the bottom row.
pub(super) fn stops_right(profile: Profile, your_counters_right: Option<f32>) -> Option<f32> {
    let stops = profile
        .data()
        .hud
        .table
        .contains(&Piece::StepStops)
        .then(|| face_centre(Side::YOU, profile).x + size::STEPS_WIDTH / 2.0)?;
    let stops = your_counters_right.map_or(stops, |right| stops.max(right));
    // On a table of more than two players, another player's region can stand in the bottom
    // row between the viewer's and the dock, with its life total where a long label of the
    // dock would reach.
    let window = profile.window().size;
    let dock_left = window.width - DOCK_RIGHT - size::BUTTON_WIDTH;
    let half_orb = size::ORB_WIDTH * profile.data().play.life.orb_scale / 2.0;
    Some(
        profile
            .seated_sides()
            .filter(|&side| side != Side::YOU)
            .map(|side| face_centre(side, profile))
            .filter(|face| face.y > window.height / 2.0 && face.x < dock_left)
            .fold(stops, |right, face| right.max(face.x + half_orb)),
    )
}

/// The line under the title of `prompt` that says how to answer, where the session sends one,
/// in body type `size` points high: Arena draws "Click an option below to select it." under
/// "Choose One" (`SN9QFe2kM4Y 14:02.5`).
pub(in crate::prompts) fn subtitle(
    prompt: &PromptView,
    words: &Words,
    size: f32,
) -> Option<Element> {
    (!prompt.subtitle.is_empty()).then(|| {
        text(&words.format(&prompt.subtitle))
            .style(TypeStyle {
                size,
                ..type_style::BODY
            })
            .text_align(TextAlign::Center)
            .passes(true)
    })
}
