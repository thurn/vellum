//! The pill that says what a prompt asks on the phone, and where it stands.

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::tokens::{color, type_style};
use kit_scene::Candidate;
use kit_text::text::TypeStyle;
use kit_ui::element::{Align, Anchor, Element, TextAlign, column, text};
use vellum_protocol::prompt::PromptView;

use super::{PromptSlots, beside, table_rows};
use crate::hud::placement_scene::{Group, PlacementScene, inset, rect};

/// The space between vertical pile boxes, narrowed around the spell on the stack.
pub(super) fn split_gap(input: &crate::hud::HudIn, bar: Rect, gap: f32) -> Option<Rect> {
    let piles = crate::prompts::Piles::of(input.prompt?)?;
    let boxes =
        game_table::table::tray_boxes(&piles.held(None), input.profile.tray(), input.window.size);
    let [first, second] = boxes.as_slice() else {
        return None;
    };
    let top = first.bottom();
    if second.y <= top {
        return None;
    }
    let (mut left, mut right) = (bar.x, bar.right());
    for card in input
        .placement_scene
        .into_iter()
        .flat_map(|scene| scene.group(Group::Stack))
    {
        if card.y < second.y && card.bottom() > top {
            let before = card.x - gap;
            let after = card.right() + gap;
            if before - left >= right - after {
                right = right.min(before);
            } else {
                left = left.max(after);
            }
        }
    }
    (right > left).then(|| rect(left, top, right - left, second.y - top))
}

/// How many lines `subtitle`, if any, at `size` takes in a pill `width` wide. A
/// long subtitle, such as ward's warning, wraps, and the pill is placed clear of the cards at
/// the height of all its lines.
fn lines(subtitle: Option<&str>, size: f32, width: f32, slots: &PromptSlots<'_>) -> f32 {
    subtitle.map_or(0.0, |subtitle| {
        let room = (width - 2.0 * slots.metrics.pill_padding).max(1.0);
        let wide = slots.metrics.text_width(subtitle, size * slots.font_scale);
        (wide / room).ceil().max(1.0)
    })
}

/// Where the pill with what a prompt asks stands on the phone.
#[derive(Clone, Copy)]
enum PillPlace {
    /// Centred on the middle band's line, or at the nearest height clear of every card.
    Middle,
    /// At the same height, narrowed for buttons this wide at the middle band's left or right
    /// end.
    Beside { left: f32, right: f32 },
    /// Over the viewer's strip, its foot at this height, beside the stacked buttons, while the
    /// table lies under a shade.
    Over(f32),
}

impl PillPlace {
    fn beside_controls(held: bool, over: f32, left: f32, right: f32) -> Self {
        if held {
            Self::Over(over)
        } else if (left > 0.0) == (right > 0.0) {
            // Buttons at both ends can leave too little room to wrap the pill without covering a row.
            Self::Middle
        } else {
            Self::Beside { left, right }
        }
    }
}

/// Places the phone bar's question beside its controls and records the occupied box.
pub(super) fn in_bar(
    asks: &str,
    prompt: &PromptView,
    slots: &PromptSlots<'_>,
    over: f32,
    (left, right): (f32, f32),
) -> Option<(Element, Rect)> {
    (!asks.is_empty()).then(|| {
        let place = PillPlace::beside_controls(slots.held, over, left, right);
        let controls = beside::Controls { over, left, right };
        let (element, bounds) = pill(asks, prompt, place, &controls, slots);
        if let Some(scene) = slots.scene {
            scene.register_prompt_pill(bounds);
        }
        (element, bounds)
    })
}

/// The width of the narrowest pill that breaks no word of the title `asks`, or of the subtitle
/// `below` at `below_size`, over two lines.
fn least_width(asks: &str, below: Option<&str>, below_size: f32, slots: &PromptSlots<'_>) -> f32 {
    let scaled = below_size * slots.font_scale;
    let sub_word = below
        .into_iter()
        .flat_map(str::split_whitespace)
        .map(|word| slots.metrics.text_width(word, scaled))
        .fold(0.0, f32::max);
    slots.word_width(asks).max(sub_word) + 2.0 * slots.metrics.pill_padding
}

/// The pill that says what `prompt` asks, `asks`, at `place`, with the prompt's subtitle on a
/// line under it where it has one: a fixed width, so that a long question is laid out on as
/// many lines as it takes. It lets the pointer through, so it never covers a card the prompt
/// picks.
fn pill(
    asks: &str,
    prompt: &PromptView,
    place: PillPlace,
    controls: &beside::Controls,
    slots: &PromptSlots<'_>,
) -> (Element, Rect) {
    let style = TypeStyle {
        size: slots.metrics.pill_text,
        ..type_style::TITLE
    };
    let padding = slots.metrics.pill_padding;
    let line = style.size * style.line_height + padding;
    let below_size = slots.subtitle_size();
    let below_text = (!prompt.subtitle.is_empty()).then(|| slots.words.format(&prompt.subtitle));
    let below = super::subtitle(prompt, slots.words, below_size);
    let (x, end) = pill_span(asks, place, slots);
    let below_line = below_size * type_style::BODY.line_height;
    let tall =
        |width: f32| line + below_line * lines(below_text.as_deref(), below_size, width, slots);
    let mut height = tall(end - x);
    if !matches!(place, PillPlace::Over(_)) {
        // Enlarged text makes each line taller, and the places tried on the table have to clear
        // the cards at that height.
        height = padding + (height - padding) * slots.font_scale;
    }
    let between = matches!(place, PillPlace::Over(_))
        .then(|| {
            let subtitle = below_text
                .as_deref()
                .map(|text| (text, below_size, below_line));
            let gap = slots.split_gap?;
            fit_between(slots, gap, asks, subtitle, (line, padding)).or_else(|| {
                let full = rect(slots.bar.x, gap.y, slots.bar.width, gap.height);
                (full.width > gap.width)
                    .then(|| fit_between(slots, full, asks, subtitle, (line, padding)))
                    .flatten()
            })
        })
        .flatten();
    height = between.map_or(height, |(_, tall, _)| tall);
    let one_line = between.is_some_and(|(_, _, fit)| fit);
    let between = between.map(|(gap, _, _)| gap);
    let (x, end) = between.map_or((x, end), |gap| (gap.x, gap.right()));
    let width = end - x;
    let centred = slots.middle.y + (slots.middle.height - height) / 2.0;
    let top = match place {
        PillPlace::Over(bottom) => bottom - height,
        _ => centred,
    };
    let top = between.map_or(top, |gap| gap.y + (gap.height - height) / 2.0);
    let min_width = least_width(asks, below_text.as_deref(), below_size, slots);
    let mut bounds = rect(x, top, width, height);
    let mut squeezed = None;
    let mut under_tabs = false;
    if between.is_none()
        && let Some(scene) = slots.scene
    {
        let needed = slots.pill_width(asks);
        if matches!(place, PillPlace::Over(_)) {
            let ways_width = crate::prompts::ways(prompt).next().map(|_| {
                below_text.as_deref().map_or(needed, |subtitle| {
                    let subtitle = slots
                        .metrics
                        .text_width(subtitle, below_size * slots.font_scale);
                    needed.max(subtitle + 2.0 * padding)
                })
            });
            bounds = over_slot(scene, slots, bounds, needed, min_width, ways_width);
            if let Some(clear) = clear_of_tabs(scene, slots, bounds, tall) {
                (bounds, under_tabs) = (clear, true);
            }
        } else {
            let words = (asks, below_text.as_deref().map(|text| (text, below_size)));
            let least = (slots.word_width(asks), min_width);
            (bounds, squeezed) = on_table(scene, slots, controls, words, (bounds, needed), least);
        }
    }
    let mut title = text(asks).style(style).text_align(TextAlign::Center);
    title.style.fit = one_line;
    let mut below = below;
    if let Some(scale) = squeezed {
        for words in std::iter::once(&mut title).chain(&mut below) {
            words.style.text.size *= scale / slots.font_scale;
        }
    }
    let mut pill = match below {
        Some(below) => column()
            .align_items(Align::Stretch)
            .child(title.passes(true))
            .child(below),
        None => title,
    }
    .width(bounds.width)
    .min_height(if between.is_some() || under_tabs {
        line
    } else {
        height
    })
    .background(color::PANEL)
    // A pill of two lines keeps the ends of one, rounding only its corners.
    .radius(line / 2.0)
    .passes(true);
    pill.style.padding = [padding / 2.0, padding, padding / 2.0, padding];
    pill.anchor = Some(anchor(place, between, bounds, squeezed.is_some()));
    (pill, bounds)
}

/// The point the pill of `bounds` hangs from: the middle of the gap `between` two piles or of a
/// place its words were `squeezed` into, the foot of its place over the strip, or else its top.
fn anchor(place: PillPlace, between: Option<Rect>, bounds: Rect, squeezed: bool) -> Anchor {
    let middle = |y: f32| Anchor::Point(Vec2::new(bounds.x, y), Vec2::new(0.0, 0.5));
    match (between, place) {
        (Some(gap), _) => middle(gap.y + gap.height / 2.0),
        // The box is as tall as the estimated lines, which can be more than the words take.
        (None, _) if squeezed => middle(bounds.y + bounds.height / 2.0),
        (None, PillPlace::Over(_)) => Anchor::Point(Vec2::new(bounds.x, bounds.bottom()), Vec2::Y),
        (None, _) => Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO),
    }
}

/// Where the pill stands when its place above the life orb, `bounds`, would run its question under
/// the zone tabs, as a long translation did. The stacked buttons stand beside the orb, so there it
/// takes the whole strip, on fewer lines, and moves down into the gap over the orb as far as its
/// first line needs to clear the tabs. Its padding may run under them. `tall` is its height at a
/// width. `None` where it clears the tabs already or stands elsewhere.
fn clear_of_tabs(
    scene: &PlacementScene,
    slots: &PromptSlots<'_>,
    bounds: Rect,
    tall: impl Fn(f32) -> f32,
) -> Option<Rect> {
    let tabs = slots.tabs_bottom.filter(|&tabs| bounds.y < tabs)?;
    let (_, orb) = scene.viewer_orb()?;
    let room = orb.y - bounds.bottom();
    if room < 0.0 {
        return None;
    }
    let high = tall(slots.asked.width);
    let top = bounds.bottom() - high;
    let down = (tabs - top - slots.metrics.pill_padding / 2.0).clamp(0.0, room);
    Some(rect(slots.asked.x, top + down, slots.asked.width, high))
}

/// Where the pill holding `words`, a question and the line under it with its size, stands on a
/// table that is not shaded. Where no line across the screen clears the cards, it is fitted in
/// beside them (`beside::place`), and the font scale its words take there is given too: the
/// player's, or the largest below it that leaves the stack uncovered. The pill would stand at
/// `preferred`, and takes `needed` to say the question on one line. `least` is the width of the
/// question's longest word, and that of a pill which holds the longest word of either.
fn on_table(
    scene: &PlacementScene,
    slots: &PromptSlots<'_>,
    controls: &beside::Controls,
    words: (&str, Option<(&str, f32)>),
    (preferred, needed): (Rect, f32),
    (word_width, min_width): (f32, f32),
) -> (Rect, Option<f32>) {
    let clear = pill_slot(scene, slots, words, (preferred, needed), word_width);
    if clear.is_none() {
        let smaller = (slots.metrics.pill_smaller_text)
            .into_iter()
            .filter(|scale| *scale < slots.font_scale);
        let fitted = std::iter::once(slots.font_scale)
            .chain(smaller)
            .find_map(|scale| {
                let least = min_width * scale / slots.font_scale;
                let room = beside::place(scene, slots, controls, words, (least, scale))?;
                Some((room, Some(scale)))
            });
        if let Some(fitted) = fitted {
            return fitted;
        }
    }
    let bounds = clear.unwrap_or(preferred);
    (clear_life_orb(bounds, words, slots, scene), None)
}

/// The room the stacked buttons take at the right end of the strip whose foot is at `over`: a
/// button's least width, or as much as they were laid out with where a longer label, such as
/// "Cast Lightning Bolt", makes them wider and they stand on the pill's line. The least width
/// where the wider room would leave the pill too narrow for the longest word of `asks`.
fn stacked_width(asks: &str, over: f32, slots: &PromptSlots) -> f32 {
    let metrics = &slots.metrics;
    let line = metrics.pill_text * type_style::TITLE.line_height + metrics.pill_padding;
    let most = slots.asked.width
        - metrics.gap
        - 2.0 * metrics.pill_padding
        - slots.word_width(asks).max(metrics.button_min_width);
    (slots.scene.and_then(PlacementScene::prompt_stack))
        .filter(|stack| stack.y < over && stack.bottom() > over - line)
        .map(|stack| slots.asked.right() - stack.x)
        .filter(|&taken| taken <= most)
        .map_or(metrics.button_min_width, |taken| {
            taken.max(metrics.button_min_width)
        })
}

/// The left and right edges available to the pill at `place` before checking `split_gap`.
fn pill_span(asks: &str, place: PillPlace, slots: &PromptSlots<'_>) -> (f32, f32) {
    let room = |taken: f32| {
        if taken > 0.0 {
            taken + slots.metrics.gap
        } else {
            0.0
        }
    };
    let (left, right) = match place {
        PillPlace::Middle => (0.0, 0.0),
        PillPlace::Beside { left, right } => (room(left), room(right)),
        PillPlace::Over(over) => (0.0, room(stacked_width(asks, over, slots))),
    };
    let area = if matches!(place, PillPlace::Over(_)) {
        slots.asked
    } else {
        slots.bar
    };
    if matches!(place, PillPlace::Over(_)) {
        return (area.x + left, area.right() - right);
    }
    // On the middle band's line, the pill stands beside the phase icon and between the
    // shared piles, if the game has them. Its rounded end may run under the icon by its
    // padding, which holds no text, so that a crowded band leaves its words more room.
    let padding = slots.metrics.pill_padding;
    let (phase_left, phase_right) = slots.phase;
    let (start, end) = slots.middle_room();
    let band_end = slots.middle.right();
    let (start, end) = (
        start.min(phase_right - padding).max(slots.middle.x),
        end.max(phase_left + padding).min(band_end),
    );
    let beside = ((area.x + left).max(start), (area.right() - right).min(end));
    // Where that is too narrow for the longest word, the pill takes the icon's room, and
    // the bar leaves the icon out (`PromptSlots::phase_icon`).
    if beside.1 - beside.0 - 2.0 * padding >= slots.word_width(asks) {
        beside
    } else {
        (
            (area.x + left).max(slots.middle.x),
            (area.right() - right).min(band_end),
        )
    }
}

/// Fit the instruction between vertical piles, clear of their cards and labels, and whether
/// it stays on one line, shrunk to the gap's width (`Style::fit`). The words must fit in the
/// space between the two piles' boxes, but the pill's padding, which holds no words, may run
/// over the empty edges of the boxes. On a landscape phone the boxes of a shared library's top
/// and bottom stand too close for two lines, and anywhere else the pill would cover the label
/// of the lower pile or the viewer's life total, so there the words stay on one line, shrunk
/// where they need to be, but never below the least text size the phone allows.
fn fit_between(
    slots: &PromptSlots,
    gap: Rect,
    asks: &str,
    subtitle: Option<(&str, f32, f32)>,
    (line, padding): (f32, f32),
) -> Option<(Rect, f32, bool)> {
    // The boxes' own edges stand clear of their cards and labels, so the words may take the
    // whole height between them.
    let room = gap.height;
    let inner = gap.width - 2.0 * padding;
    if inner < slots.word_width(asks) {
        return None;
    }
    if let Some((sub_text, sub_size, sub_line)) = subtitle {
        let sub_scaled = sub_size * slots.font_scale;
        let sub_word = sub_text
            .split_whitespace()
            .map(|word| slots.metrics.text_width(word, sub_scaled))
            .fold(0.0, f32::max);
        if inner < sub_word {
            return None;
        }
        let title_lines = (slots
            .metrics
            .text_width(asks, slots.metrics.pill_text * slots.font_scale)
            / inner)
            .ceil()
            .max(1.0);
        let sub_lines = (slots.metrics.text_width(sub_text, sub_scaled) / inner)
            .ceil()
            .max(1.0);
        let scaled_line = (line - padding) * slots.font_scale;
        let text_height = scaled_line * title_lines + sub_line * slots.font_scale * sub_lines;
        return (text_height <= room).then_some((gap, text_height + padding, false));
    }
    let lines = (slots.pill_width(asks) / gap.width).ceil().max(1.0);
    if line * lines - padding <= room {
        return Some((gap, line * lines, false));
    }
    // A profile that sets no least text size lets the words shrink not at all.
    let least = if slots.text_points > 0.0 {
        (slots.text_points / slots.metrics.pill_text).min(1.0)
    } else {
        1.0
    };
    let shrunk = (slots.pill_width(asks) - 2.0 * padding) * least + 2.0 * padding;
    (line - padding <= room && shrunk <= gap.width).then_some((gap, line, true))
}

/// Held cards shade the battlefield. A casting chooser keeps its heading beside the life orb
/// when moving it above the orb would put the heading over the cards.
fn over_slot(
    scene: &PlacementScene,
    slots: &PromptSlots,
    preferred: Rect,
    needed: f32,
    min_width: f32,
    ways_width: Option<f32>,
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
    } else {
        Rect {
            y: orb.y - gap - preferred.height,
            ..preferred
        }
    };
    // Where the pill above the orb would cover the words or cards it must stand clear of, it
    // stands above them instead.
    let above = slots
        .keep_clear
        .filter(|words| {
            above.y < words.bottom()
                && words.y < above.bottom()
                && above.x < words.right()
                && words.x < above.right()
        })
        .map_or(above, |words| Rect {
            y: (words.y - gap - above.height).max(0.0),
            ..above
        });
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
    let beside_orb = ways_width.into_iter().flat_map(|needed| {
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
    scene
        .place_named(
            "prompt pill",
            vec![orb_query],
            [("prompt.asked", candidate(preferred))]
                .into_iter()
                .chain(beside_orb)
                .chain([("prompt.asked (above life orb)", candidate(above))]),
        )
        .map_or(above, |(_, bounds)| bounds)
}

/// Tries the pill at `preferred` and then at the nearest quiet height. Off the middle band,
/// where neither the phase icon, a shared pile nor a stacked button stands, the pill takes the
/// prompt's full width, or the width left of the phase button in the corner where it stands on
/// that button's lines. A pill narrower than `needed`, the width its words take on one line,
/// wraps, so it must be clear of cards for all the lines of `words`, at least two. When cards fill the middle of the board
/// from top to bottom, the pill can use the space to either side of those cards. `None` where
/// every such place is taken.
fn pill_slot(
    scene: &PlacementScene,
    slots: &PromptSlots,
    words: (&str, Option<(&str, f32)>),
    (preferred, needed): (Rect, f32),
    word_width: f32,
) -> Option<Rect> {
    let gap = slots.metrics.asked_gap;
    let padding = slots.metrics.pill_padding;
    let height = preferred.height;
    // A narrower pill can wrap. Reserve an extra line when finding its slot, or as many as the
    // words take at that width.
    let tall = |width: f32| {
        (2.0 * height - padding).max(words_height(words, width, slots.font_scale, slots))
    };
    let cards: Vec<_> = [
        Group::YourRows,
        Group::TheirRows,
        Group::Stack,
        Group::Piles,
    ]
    .into_iter()
    .flat_map(|group| scene.group(group))
    .chain(scene.viewer_controls_bounds())
    .chain(scene.viewer_pool_bounds())
    // The stepper or stacked buttons, once placed, may stand on the strip's line, such as a
    // stepper below the stack, so the pill needs a height clear of them too.
    .chain(scene.prompt_stack())
    .collect();
    let band = slots.middle;
    // Just above and below the middle band, a pill clears whatever stands on the band's line.
    let mut tops = vec![preferred.y];
    tops.extend(
        [band.y - gap - height, band.bottom() + gap]
            .into_iter()
            .chain(
                cards
                    .iter()
                    .flat_map(|card| [card.bottom() + gap, card.y - gap - height]),
            )
            .filter(|&top| top >= slots.clearance.y && top + height <= slots.strip_top()),
    );
    tops.sort_by(|a, b| (a - preferred.y).abs().total_cmp(&(b - preferred.y).abs()));
    let full_width = tops.into_iter().filter_map(|y| {
        let in_band = y < band.bottom() && y + height > band.y;
        if in_band && preferred.width - 2.0 * padding < word_width {
            return None;
        }
        let bounds = if in_band {
            Rect { y, ..preferred }
        } else {
            rect(slots.bar.x, y, slots.bar.width, height)
        };
        let high = |width: f32| {
            if width >= needed { height } else { tall(width) }
        };
        let bounds = left_of_phase(bounds, high(bounds.width), slots);
        let high = high(bounds.width);
        Some(Candidate {
            bounds,
            clearance: rect(slots.bar.x, y - gap, slots.bar.width, high + 2.0 * gap),
        })
    });

    let end = preferred.right();
    let (left, right) = cards
        .iter()
        .filter(|card| {
            card.y < preferred.y + tall(preferred.width) + gap && card.bottom() > preferred.y - gap
        })
        .fold((end, preferred.x), |(left, right), card| {
            (left.min(card.x), right.max(card.right()))
        });
    let start = preferred.x;
    let room = [((right + gap).max(start), end), (start, left - gap)];
    let beside = room
        .into_iter()
        .filter(|(left, right)| {
            let width = right - left;
            width >= slots.metrics.button_min_width && width - 2.0 * padding >= word_width
        })
        .map(|(left, right)| {
            let width = right - left;
            let bounds = rect(left, preferred.y, width, height);
            let clearance = inset(
                Rect {
                    height: tall(width),
                    ..bounds
                },
                -gap,
            );
            Candidate {
                bounds,
                clearance: clearance.clearance,
            }
        });
    // A full-width pill can reach the opponent's piles when the rows push it up.
    let mut obstacles = table_rows();
    obstacles.push(Group::Piles.children());
    obstacles.push(PlacementScene::prompt_stack_query());
    scene
        .place_named(
            "prompt pill",
            obstacles,
            full_width
                .chain(beside)
                .map(|candidate| ("prompt.bar", candidate)),
        )
        .map(|(_, bounds)| bounds)
}

/// `bounds`, the box of a pill whose words are `tall` high there, ending left of the phase button
/// in the column's corner where the pill stands on the button's lines, since the button is drawn
/// over it.
fn left_of_phase(bounds: Rect, tall: f32, slots: &PromptSlots) -> Rect {
    slots
        .phase_corner
        .filter(|button| {
            button.x < bounds.right() && button.y < bounds.y + tall && bounds.y < button.bottom()
        })
        .map_or(bounds, |button| Rect {
            width: button.x - slots.metrics.asked_gap - bounds.x,
            ..bounds
        })
}

/// Estimates how many lines `text` wraps to inside `inner` width at font size `size`.
fn wrapped_lines(
    text: &str,
    inner: f32,
    size: f32,
    metrics: &kit_base::data::profiles::FloatingPrompt,
) -> usize {
    let space = metrics.text_width(" ", size);
    let mut lines = 1usize;
    let mut line_width = 0.0f32;
    for word in text.split_whitespace() {
        let word_width = metrics.text_width(word, size);
        if line_width > 0.0 && line_width + space + word_width > inner {
            lines += 1;
            line_width = word_width;
        } else {
            if line_width > 0.0 {
                line_width += space;
            }
            line_width += word_width;
        }
    }
    lines
}

/// Estimates how tall a pill `width` wide is with a question and, under it, a line of the size
/// given with it, each wrapped onto as many lines as it takes at `font_scale`.
pub(super) fn words_height(
    (asks, subtitle): (&str, Option<(&str, f32)>),
    width: f32,
    font_scale: f32,
    slots: &PromptSlots<'_>,
) -> f32 {
    let padding = slots.metrics.pill_padding;
    let inner = (width - 2.0 * padding).max(1.0);
    let tall = |text, size: f32, line_height: f32| {
        let size = size * font_scale;
        size * line_height * wrapped_lines(text, inner, size, &slots.metrics) as f32
    };
    let title = tall(asks, slots.metrics.pill_text, type_style::TITLE.line_height);
    let below = subtitle.map_or(0.0, |(text, size)| {
        tall(text, size, type_style::BODY.line_height)
    });
    title + below + padding
}

/// Enlarged text can wrap below the reserved space. Move the pill up when its
/// estimated height would reach the viewer's life orb.
fn clear_life_orb(
    mut bounds: Rect,
    words: (&str, Option<(&str, f32)>),
    slots: &PromptSlots<'_>,
    scene: &PlacementScene,
) -> Rect {
    if slots.font_scale <= 1.0 {
        return bounds;
    }
    let Some((_, orb)) = scene.viewer_orb() else {
        return bounds;
    };
    if bounds.x >= orb.right() || orb.x >= bounds.right() || bounds.y >= orb.bottom() {
        return bounds;
    }

    let height = words_height(words, bounds.width, slots.font_scale, slots);
    let gap = slots.metrics.asked_gap;
    if orb.y < bounds.y + height + gap {
        bounds.y = (orb.y - gap - height).max(slots.clearance.y);
    }
    bounds
}
