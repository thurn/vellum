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
        right = right.max(slot.rect.right());
        bottom = bottom.max(slot.rect.bottom());
        // A window shorter than `SHORT_WINDOW_HEIGHT` scales the dock down into its corner
        // and tightens its bottom margin, so the buttons stand lower than the slot
        // (`scale_short_dock` in `prompts::bar::question`).
        let scale = (window.size.height / size::SHORT_WINDOW_HEIGHT).min(1.0);
        if scale < 1.0 {
            let t = ((size::SHORT_WINDOW_HEIGHT - window.size.height)
                / (size::SHORT_WINDOW_HEIGHT - size::MIN_WINDOW_HEIGHT))
                .clamp(0.0, 1.0);
            let inset = kit_ui::layout::DOCK_BOTTOM * scale - t * size::SHORT_DOCK_BOTTOM_TIGHTEN;
            bottom = slot.rect.bottom() + kit_ui::layout::DOCK_BOTTOM - inset;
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

/// The opponent's hand and the browser toggle share the right of the phone's top strip.
/// Put as many badges as fit between the revealed cards and the life total, then stack the
/// rest down the left edge below the library, clear of the hand even when the browser closes.
fn opponent_badge(input: &HudIn<'_>, side: Side, mut area: Rect, along: usize) -> Option<Rect> {
    let life = super::super::players::face_centre(side, input.profile);
    let right = life.x - size::ICON_BUTTON / 2.0 - space::M;
    let mut left = input.profile.slot(SlotName::RevealedPile)?.rect.right();
    if let Some(line) = input.profile.companion(side)
        && line.x < right
        && input
            .played
            .or(input.view)
            .is_some_and(|view| view.players.at(side).companion.is_some())
    {
        left = left.max(line.right());
    }
    let stride = area.width + space::S;
    let fits = ((right - left) / stride).floor() as usize;
    if along < fits {
        area.x = right - area.width - along as f32 * stride;
    } else {
        let library = input.profile.library(side)?;
        area.x = (library.centre().x - area.width / 2.0).max(input.window.safe_area.left);
        area.y = library.bottom() + space::S + (along - fits) as f32 * (area.height + space::S);
        // On a phone held sideways, the opponent's hand starts just below their library.
        // Push the stacked badge below the hand band so it clears hand cards even before
        // their frame pose enters `placement_scene`.
        if input
            .profile
            .data()
            .table
            .banded
            .is_some_and(|banded| banded.opponent_hand.toggle.is_some())
        {
            area.y = area.y.max(library.bottom() + library.height + space::S);
        } else if let Some(scene) = input.placement_scene {
            for card in scene.group(crate::hud::placement_scene::Group::TheirFans) {
                if kit_scene::hit::intersection(card, area).is_some() {
                    area.y = card.bottom() + space::S;
                }
            }
        }
    }
    Some(area)
}

/// The badge's place in the row and whether it snaps into place when it moves.
pub(super) fn badge_area(input: &HudIn<'_>, side: Side, along: usize) -> Option<(Rect, bool)> {
    let mut area = input.profile.designation(side)?;
    let step = (area.width + space::S) * along as f32;
    let compact = input.profile.data().hud.floating_prompt.is_some();
    if compact && side != Side::YOU {
        return Some((opponent_badge(input, side, area, along)?, true));
    }
    if area.x + area.width / 2.0 < input.window.size.width / 2.0 {
        area.x += step;
    } else {
        area.x -= step;
    }
    let dock_shown = input.prompt.is_some()
        || input.view.is_some_and(|view| {
            matches!(
                view.status,
                vellum_protocol::protocol::Status::AwaitingResponses { .. }
            ) || crate::prompts::bar::opponent_acts(view)
        });
    if compact && side == Side::YOU && dock_shown {
        // The prompt dock stands at the right end of the same strip and grows leftwards with
        // the font scale, so a badge on the right of the life total would be drawn under the
        // dock's buttons. While a prompt is up, the row starts on the left of the life total
        // and continues away from it. It stands flush with the column under the life orb,
        // where life loss drifts. On the narrowest phone (375 points) any gap there puts
        // the badge over your graveyard.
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
            area.x = stops.right() + space::S + step;
        }
    }
    if side != Side::YOU && kit_scene::hit::intersection(area, prompt_bar(input)).is_some() {
        let bar = prompt_bar(input);
        // On the desktop grid, the opponents who sit along the bottom edge have their row
        // under their life total, which can stand where the prompt bar's buttons (such as
        // "To Combat") are. A plate is opaque to presses, so it would sit over a button. The
        // row goes under the bar instead, or when the window has no room there, ends where the
        // bar's slot begins.
        let below = bar.bottom() + space::S;
        if below + area.height <= input.window.size.height {
            area.y = below;
        } else {
            area.x = area.x.min(bar.x - space::S - area.width);
        }
    }
    // The viewer's later badges leave the table's edge when a prompt goes, and snap back too.
    Some((area, compact && along > 0))
}

/// Where the viewer's badge `along` badges from the first stands on a banded layout while a
/// prompt is up. Nothing else fits in the strip at every font scale: the viewer's graveyard ends
/// where the first badge begins, and on the right a dock grown by longer words leaves less than
/// a badge's width beside the life total. The battlefield's rows keep the table's left edge above
/// the viewer's piles free, so the other badges stack up that edge from the library, where Arena
/// keeps the monarch's badge on the desktop. A revealed companion's line stands there first.
fn edge_column(input: &HudIn<'_>, area: Rect, along: usize) -> Option<Rect> {
    let library = input.profile.library(Side::YOU)?;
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
