//! Where each badge stands: the slot of its holder's row, moved clear of the life total, the
//! prompt's buttons and the other controls that share its part of the table.

use kit_base::data::profiles::SlotName;
use kit_base::geometry::Rect;
use kit_base::tokens::{size, space};
use vellum_protocol::protocol::Side;

use super::super::HudIn;

/// Where the prompt bar's buttons can stand: the corner the dock grows from
/// (`prompts::bar::heading`) and as far left and up as the widest bar reaches, whatever the
/// profile's slot for the bar measures.
fn prompt_bar(input: &HudIn<'_>) -> Rect {
    let window = input.window;
    let (mut right, mut bottom) = (
        window.size.width - window.safe_area.right - kit_ui::layout::DOCK_RIGHT,
        window.size.height - window.safe_area.bottom - kit_ui::layout::DOCK_BOTTOM,
    );
    if let Some(slot) = input.profile.slot(SlotName::PromptBar) {
        right = right.max(slot.rect.x + slot.rect.width);
        bottom = bottom.max(slot.rect.y + slot.rect.height);
        // A window shorter than `SHORT_WINDOW_HEIGHT` scales the dock down into its corner
        // and tightens its bottom margin, so the buttons stand lower than the slot
        // (`scale_short_dock` in `prompts::bar::question`).
        let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
        if scale < 1.0 {
            let t = ((size::SHORT_WINDOW_HEIGHT - window.size.height)
                / (size::SHORT_WINDOW_HEIGHT - size::MIN_WINDOW_HEIGHT))
                .clamp(0.0, 1.0);
            let inset = kit_ui::layout::DOCK_BOTTOM * scale - t * size::SHORT_DOCK_BOTTOM_TIGHTEN;
            bottom = slot.rect.y + slot.rect.height + kit_ui::layout::DOCK_BOTTOM - inset;
        }
    }
    // The bar is as wide as its slot, or half the window where the profile places none.
    let width =
        (input.profile.slot(SlotName::PromptBar)).map_or(window.size.width / 2.0, |s| s.rect.width);
    let height = size::ICON_BUTTON;
    Rect {
        x: right - width,
        y: bottom - height,
        width,
        height,
    }
}

/// The badge's place in the row and whether it shares its place with the browser toggle, so that
/// it moves clear of it while that is up.
pub(super) fn badge_area(input: &HudIn<'_>, side: Side, along: usize) -> Option<(Rect, bool)> {
    let mut area = input.profile.designation(side)?;
    let step = (area.width + space::S) * along as f32;
    let compact = input.profile.data().hud.floating_prompt.is_some();
    // The phone's browser toggle occupies the opponent's usual badge slot. While the toggle
    // is present, start on the other side of their life total and continue away from it.
    let shares_browser_spot = compact
        && side != Side::YOU
        && input
            .profile
            .slot(SlotName::PromptBrowser)
            .is_some_and(|slot| kit_scene::hit::intersection(area, slot.rect).is_some());
    // A prompt with no card browser can stand a lands row's button in the toggle's slot instead.
    let beside_browser = shares_browser_spot
        && input.prompt.is_some_and(|prompt| {
            crate::prompts::has_browser(prompt)
                || crate::prompts::bar::stands_in_toggle_slot(prompt, input)
        });
    if beside_browser {
        let life = super::super::players::face_centre(side, input.profile);
        area.x = life.x - size::ICON_BUTTON / 2.0 - space::M - area.width - step;
        // The pile button for revealed cards stands on that side of the life total, so while
        // cards are revealed the row goes under the strip instead of over the button.
        if let Some(pile) = input
            .profile
            .slot(SlotName::RevealedPile)
            .filter(|slot| kit_scene::hit::intersection(area, slot.rect).is_some())
        {
            area.y = pile.rect.y + pile.rect.height + space::S;
        }
    } else if area.x + area.width / 2.0 < input.window.size.width / 2.0 {
        area.x += step;
    } else {
        area.x -= step;
    }
    if compact && side == Side::YOU && input.prompt.is_some() {
        // The prompt dock stands at the right end of the same strip and grows leftwards with
        // the font scale, so a badge on the right of the life total would be drawn under the
        // dock's buttons. While a prompt is up, the row starts on the left of the life total
        // and continues away from it, the way the opponent's row does beside the browser. It
        // stands flush with the column under the life orb, where life loss drifts: on the
        // narrowest phone (375 points) any gap there puts the badge over your graveyard.
        let life = super::super::players::face_centre(side, input.profile);
        if along == 0 {
            area.x = life.x - size::ICON_BUTTON / 2.0 - area.width;
        } else if let Some(column) = edge_column(input, area, along) {
            // It moves between the strip and the edge as prompts come and go, so it snaps
            // there and back instead of gliding over the life total.
            return Some((column, true));
        } else {
            area.x = life.x
                + size::ICON_BUTTON / 2.0
                + space::S
                + (along - 1) as f32 * (area.width + space::S);
        }
    } else if compact && side == Side::YOU && along == 0 {
        // Life loss can drift below the life orb into the strip where the first badge sits.
        let life = super::super::players::face_centre(side, input.profile);
        area.x = area.x.max(life.x + size::ICON_BUTTON / 2.0 + space::S);
    }
    // A region too narrow for its back row beside its step stops stands them above its life
    // total (`Profile::stops_raise`), where the badge row's usual place is. A plate is opaque to
    // presses, so the row starts at the stops' right end instead and continues away from it.
    if input.profile.stops_raise(side) > 0.0
        && let Some(stops) = super::super::steps::bounds(side, input.profile)
    {
        let first = Rect {
            x: area.x - step,
            ..area
        };
        if kit_scene::hit::intersection(first, stops).is_some() {
            area.x = stops.x + stops.width + space::S + step;
        }
    }
    if side != Side::YOU && kit_scene::hit::intersection(area, prompt_bar(input)).is_some() {
        let bar = prompt_bar(input);
        // On the desktop grid, the opponents who sit along the bottom edge have their row
        // under their life total, which can stand where the prompt bar's buttons (such as
        // "To Combat") are. A plate is opaque to presses, so it would sit over a button. The
        // row goes under the bar instead, or when the window has no room there, ends where the
        // bar's slot begins.
        let below = bar.y + bar.height + space::S;
        if below + area.height <= input.window.size.height {
            area.y = below;
        } else {
            area.x = area.x.min(bar.x - space::S - area.width);
        }
    }
    // The badge crosses the life total when the toggle appears or goes, so it never glides on
    // a layout where it can: a glide would carry it over the opponent's portrait. The viewer's
    // later badges leave the table's edge when a prompt goes (see above), and snap back too.
    let leaves_edge = compact && side == Side::YOU && along > 0;
    Some((area, shares_browser_spot || leaves_edge))
}

/// Where the viewer's badge `along` badges from the first stands on a banded layout while a
/// prompt is up. Nothing else fits in the strip at every font scale: the viewer's graveyard ends
/// where the first badge begins, and on the right a dock grown by longer words leaves less than
/// a badge's width beside the life total. The battlefield's rows keep the table's left edge above
/// the viewer's piles free, so the other badges stack up that edge from the library, where Arena
/// keeps the monarch's badge on the desktop. A revealed companion's line stands there first.
fn edge_column(input: &HudIn<'_>, area: Rect, along: usize) -> Option<Rect> {
    let library = input.profile.your_library()?;
    let mut floor = library.y;
    if let Some(line) = input.profile.companion(Side::YOU).filter(|_| {
        (input.played.or(input.view))
            .is_some_and(|view| view.players.at(Side::YOU).companion.is_some())
    }) {
        floor = floor.min(line.y);
    }
    Some(Rect {
        x: (library.x + (library.width - area.width) / 2.0).max(input.window.safe_area.left),
        y: floor - along as f32 * (area.height + space::S),
        ..area
    })
}

/// Where the max-speed plate, two slots wide, stands when its slot is `area`.
pub(super) fn two_slots(input: &HudIn<'_>, mut area: Rect, side: Side, along: usize) -> Rect {
    let compact = input.profile.data().hud.floating_prompt.is_some();
    if compact && side == Side::YOU && input.prompt.is_some() && along == 0 {
        // While a prompt is up, the viewer's first badge stands on the left of the life total
        // (see `badge_area`). The two-slot plate extends right from its slot, so it would reach
        // over the life total and the prompt dock's buttons: it takes the slot beside its own,
        // so that it ends where a one-slot badge would.
        area.x -= area.width + space::S;
    } else if area.x + area.width / 2.0 >= input.window.size.width / 2.0 {
        // A row that runs leftwards from the right edge gives it the slot beside this one, so
        // that it never reaches the corner's menu button.
        area.x -= area.width + space::S;
        if compact {
            // On a phone the life total stands to its left: stay clear of its number, which is
            // narrower than the portrait, so that the plate also clears the menu button.
            let life = super::super::players::face_centre(side, input.profile);
            area.x = area
                .x
                .max(life.x + size::ICON_BUTTON / 2.0 / 2.0 + space::S);
        }
    }
    area
}
