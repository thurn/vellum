//! Where the pill stands while a prompt shades the table: over the viewer's strip, or beside, above
//! or below their life orb, clear of what the prompt draws over the shade.

use kit_base::geometry::Rect;
use kit_scene::Candidate;
use kit_scene::hit::intersection;

use super::PromptSlots;
use super::pill::{left_of_phase, lines, words_height};
use crate::hud::placement_scene::{PlacementScene, rect};

/// Where the pill holding `words`, a question and the line under it with its size, stands while the
/// table is shaded. It would stand at `preferred`. `line` and `below_line` are the heights of the
/// question's line and of one under it, and the dock's buttons begin at `dock_left`.
pub(super) fn on_shade(
    scene: &PlacementScene,
    slots: &PromptSlots<'_>,
    words: (&str, Option<(&str, f32)>),
    preferred: Rect,
    (line, below_line): (f32, f32),
    min_width: f32,
    dock_left: f32,
) -> Rect {
    let needed = slots.pill_width(words.0);
    let ways = slots.ways.map(|area| {
        let widths = (needed, preferred.width);
        let (needed, height) = ways_size(words.1, widths, (line, below_line), slots);
        WaysHeading {
            area,
            needed,
            height,
            words,
        }
    });
    over_slot(scene, slots, preferred, needed, min_width, dock_left, ways)
}

/// The heading of a casting chooser, which says what the ways to use a card are for.
#[derive(Clone, Copy)]
struct WaysHeading<'a> {
    /// Where the ways are drawn, which the heading must not cover.
    area: Rect,
    /// Its least width beside the life orb and its height over the strip's whole width
    /// (`ways_size`).
    needed: f32,
    height: f32,
    /// Its title and the line under it, with that line's size.
    words: (&'a str, Option<(&'a str, f32)>),
}

/// The places left and right of the life orb where a casting chooser's heading wraps onto as many
/// lines as its words take, where above the orb it would cover the ways it is about. It stands on
/// the foot of `preferred`, or as much lower as keeps it under the ways.
fn wrapped_beside_orb<'a>(
    slots: &'a PromptSlots<'_>,
    orb: Rect,
    preferred: Rect,
    min_width: f32,
    heading: WaysHeading<'a>,
) -> impl Iterator<Item = Rect> + 'a {
    let gap = slots.metrics.asked_gap;
    [
        (slots.bar.x, orb.x - gap),
        (orb.right() + gap, preferred.right()),
    ]
    .into_iter()
    .filter_map(move |(left, right)| {
        let width = preferred.width.min(right - left);
        if width < slots.metrics.button_min_width.max(min_width) {
            return None;
        }
        let height = words_height(heading.words, width, slots.font_scale, slots);
        let top = (preferred.bottom() - height).max(heading.area.bottom() + gap);
        (top + height <= slots.window_foot).then(|| rect(left, top, width, height))
    })
}

/// The least width of a casting chooser's heading beside the life orb, and its height over the
/// strip's whole width. Its title takes `needed`, and a `subtitle`, given with its size, that is
/// too long for a pill `width` wide, such as an Omen's, wraps there: the pill's height already
/// counts its lines at that width. `line` and `below_line` are the lines' heights.
fn ways_size(
    subtitle: Option<(&str, f32)>,
    (needed, width): (f32, f32),
    (line, below_line): (f32, f32),
    slots: &PromptSlots<'_>,
) -> (f32, f32) {
    let Some((text, size)) = subtitle else {
        return (needed, line);
    };
    let one_line =
        slots.metrics.text_width(text, size * slots.font_scale) + 2.0 * slots.metrics.pill_padding;
    let lines = lines(Some(text), size, slots.asked.width, slots);
    (needed.max(one_line.min(width)), line + below_line * lines)
}

/// Held cards shade the battlefield. A casting chooser keeps its heading beside the life orb
/// when moving it above the orb would put the heading over the cards. `ways` is such a heading,
/// which takes the strip's whole width above the orb where that saves a line, and wraps beside the
/// orb where it would cover the ways there.
fn over_slot(
    scene: &PlacementScene,
    slots: &PromptSlots,
    preferred: Rect,
    needed: f32,
    min_width: f32,
    dock_left: f32,
    ways: Option<WaysHeading<'_>>,
) -> Rect {
    let Some((orb_query, orb)) = scene.viewer_orb() else {
        scene.place_named(
            "prompt pill",
            Vec::new(),
            [("prompt.asked", preferred.into())],
        );
        return preferred;
    };
    let gap = slots.metrics.asked_gap;
    // The pill stands beside the words the tray writes under an ordered pile: left of them,
    // or else right of them where they begin at the band's left end, as on the landscape phone,
    // provided that space is wide enough for the pill's longest word.
    let (left, right) = slots.middle_room();
    let beside = slots.keep_clear.and_then(|words| {
        [(left, words.x - gap), (words.right() + gap, right)]
            .into_iter()
            .find(|(from, to)| to - from >= slots.metrics.button_min_width.max(min_width))
    });
    let preferred = beside.map_or(preferred, |(from, to)| Rect {
        x: from,
        width: to - from,
        ..preferred
    });
    // When beside is too narrow for the scaled words, the pill moves above the life orb and can
    // use the full strip width so the wrapped instruction stays clear of the pile-ends label.
    let above = if beside.is_none() && slots.keep_clear.is_some() {
        Rect {
            x: slots.asked.x,
            y: orb.y - gap - preferred.height,
            width: slots.asked.width,
            ..preferred
        }
    } else if let Some(ways) = ways.filter(|ways| ways.height < preferred.height) {
        rect(
            slots.asked.x,
            orb.y - gap - ways.height,
            slots.asked.width,
            ways.height,
        )
    } else {
        Rect {
            y: orb.y - gap - preferred.height,
            ..preferred
        }
    };
    let above = above_words(slots, above);
    // Raised that far, it can reach the phone's phase button in the column's corner.
    let above = left_of_phase(above, above.height, slots);
    let candidate = |bounds: Rect| {
        let extra_line = if bounds.width < needed {
            bounds.height - slots.metrics.pill_padding
        } else {
            0.0
        };
        Candidate {
            bounds,
            clearance: rect(
                bounds.x,
                bounds.y - extra_line,
                bounds.width,
                bounds.height + extra_line,
            ),
        }
    };
    let beside_orb = ways.into_iter().flat_map(|WaysHeading { needed, .. }| {
        [
            (slots.bar.x, orb.x - gap),
            (orb.right() + gap, preferred.right()),
        ]
        .into_iter()
        .filter_map(move |(left, right)| {
            let width = preferred.width.min(right - left);
            (width >= needed).then(|| {
                let x = preferred.x.min(right - width).max(left);
                (
                    "prompt.asked (beside life orb)",
                    candidate(rect(x, preferred.y, width, preferred.height)),
                )
            })
        })
    });
    let covered = ways.filter(|ways| intersection(above, ways.area).is_some());
    let wrapped = (covered.into_iter())
        .flat_map(|heading| wrapped_beside_orb(slots, orb, preferred, min_width, heading))
        .map(|bounds| ("prompt.asked (wrapped beside life orb)", bounds.into()));
    let below_orb = below_orb_slot(slots, orb, preferred, min_width, dock_left);
    // The counter badges beside each orb, such as energy, are drawn over the shade and the pill.
    let mut of = vec![orb_query, PlacementScene::player_counters_query()];
    if let Some((opponent_query, _)) = scene.opponent_orb() {
        of.push(opponent_query);
    }
    scene
        .place_named(
            "prompt pill",
            of,
            [("prompt.asked", candidate(preferred))]
                .into_iter()
                .chain(beside_orb)
                .chain(wrapped)
                .chain([("prompt.asked (above life orb)", candidate(above))])
                .chain(
                    below_orb.map(|bounds| ("prompt.asked (below life orb)", candidate(bounds))),
                ),
        )
        .map_or(below_orb.unwrap_or(above), |(_, bounds)| bounds)
}

/// `above`, the pill's place above the life orb, raised to stand above the words or cards it must
/// keep clear of where it would cover them.
fn above_words(slots: &PromptSlots, above: Rect) -> Rect {
    slots
        .keep_clear
        .filter(|words| {
            above.y < words.bottom()
                && words.y < above.bottom()
                && above.x < words.right()
                && words.x < above.right()
        })
        .map_or(above, |words| Rect {
            y: (words.y - slots.metrics.asked_gap - above.height).max(0.0),
            ..above
        })
}

/// A fallback slot below the viewer's life orb and any `keep_clear` region for short landscape
/// viewports where pushing the pill above `keep_clear` would collide with the opponent's orb.
fn below_orb_slot(
    slots: &PromptSlots,
    orb: Rect,
    preferred: Rect,
    min_width: f32,
    dock_left: f32,
) -> Option<Rect> {
    let gap = slots.metrics.asked_gap;
    let floor = slots
        .keep_clear
        .map_or(orb.bottom(), |words| orb.bottom().max(words.bottom()));
    let y = floor + gap;
    if y + preferred.height > slots.window_foot {
        return None;
    }
    let mut bounds = Rect {
        x: slots.asked.x,
        y,
        width: slots.asked.width,
        height: preferred.height,
    };
    if bounds.y < slots.dock.bottom() && slots.dock.y < bounds.bottom() {
        bounds.width = bounds.width.min(dock_left - gap - bounds.x);
    }
    bounds = left_of_phase(bounds, bounds.height, slots);
    (bounds.width >= slots.metrics.button_min_width.max(min_width)).then_some(bounds)
}
