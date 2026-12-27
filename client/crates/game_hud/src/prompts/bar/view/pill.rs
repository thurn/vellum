//! The pill that says what a prompt asks on the phone, and where it stands.

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::tokens::{color, type_style};
use kit_scene::Candidate;
use kit_scene::hit::intersection;
use kit_text::text::TypeStyle;
use kit_ui::element::{Align, Anchor, Element, TextAlign, column, text};
use vellum_protocol::prompt::{PromptView, ShapeBody};

use super::piles::{between_piles, under_piles};
use super::shaded::on_shade;
use super::{PromptSlots, beside, table_rows};
use crate::hud::placement_scene::{Group, PlacementScene, inset, rect};

/// How many lines `subtitle`, if any, at `size` takes in a pill `width` wide. A
/// long subtitle, such as ward's warning, wraps, and the pill is placed clear of the cards at
/// the height of all its lines.
pub(super) fn lines(subtitle: Option<&str>, size: f32, width: f32, slots: &PromptSlots<'_>) -> f32 {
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
    (over, dock_left): (f32, f32),
    (left, right): (f32, f32),
) -> Option<(Element, Rect)> {
    (!asks.is_empty()).then(|| {
        let place = PillPlace::beside_controls(slots.held, over, left, right);
        let controls = beside::Controls {
            over,
            dock_left,
            left,
            right,
        };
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

/// The top of a pill of `height` at `place`: standing on the place's foot, or else centred in the
/// middle band.
fn pill_top(place: PillPlace, height: f32, slots: &PromptSlots) -> f32 {
    match place {
        PillPlace::Over(bottom) => bottom - height,
        _ => slots.middle.y + (slots.middle.height - height) / 2.0,
    }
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
    let tall = |width| line + below_line * lines(below_text.as_deref(), below_size, width, slots);
    let min_width = least_width(asks, below_text.as_deref(), below_size, slots);
    let x = right_of_badges(place, (x, end), tall(end - x), min_width, slots);
    let mut height = tall(end - x);
    if !matches!(place, PillPlace::Over(_)) {
        // Enlarged text makes each line taller, and the places tried on the table have to clear
        // the cards at that height.
        height = padding + (height - padding) * slots.font_scale;
    }
    let subtitle = below_text
        .as_deref()
        .map(|text| (text, below_size, below_line));
    let between = matches!(place, PillPlace::Over(_))
        .then(|| between_piles(slots, asks, subtitle, (line, padding)))
        .flatten();
    height = between.map_or(height, |fit| fit.height);
    let one_line = between.is_some_and(|fit| fit.one_line);
    let mut squeezed = between.and_then(|fit| fit.squeezed);
    let between = between.map(|fit| fit.gap);
    let (x, end) = between.map_or((x, end), |gap| (gap.x, gap.right()));
    let width = end - x;
    let top = between.map_or_else(
        || pill_top(place, height, slots),
        |gap| gap.y + (gap.height - height) / 2.0,
    );
    let mut bounds = rect(x, top, width, height);
    let mut below_scale = 1.0;
    let words = (asks, below_text.as_deref().map(|text| (text, below_size)));
    let under = (between.is_none() && matches!(place, PillPlace::Over(_)))
        .then(|| under_piles(slots, controls, words, min_width))
        .flatten();
    if let Some((placed, scale)) = under {
        bounds = placed;
        squeezed = Some(scale);
    } else if between.is_none()
        && let Some(scene) = slots.scene
    {
        if matches!(place, PillPlace::Over(_)) {
            bounds = on_shade(
                scene,
                slots,
                words,
                bounds,
                (line, below_line),
                min_width,
                controls.dock_left,
            );
            if bounds.width < slots.bar.width
                && slots.keep_clear.is_some()
                && let Some(subtitle) = below_text.as_deref()
            {
                below_scale = one_line_scale(subtitle, below_size, bounds.width, slots);
            }
        } else {
            let least = (slots.word_width(asks), min_width);
            (bounds, squeezed) = on_table(scene, slots, controls, words, bounds, least);
        }
    }
    let title = text(asks).style(style).text_align(TextAlign::Center);
    let shrunk = squeezed.map(|scale| scale / slots.font_scale);
    let (title, below) = scaled(title, below, one_line, (below_scale, shrunk));
    let mut pill = match below {
        Some(below) => column()
            .align_items(Align::Stretch)
            .child(title.passes(true))
            .child(below),
        None => title,
    }
    .width(bounds.width)
    .min_height(match place {
        _ if between.is_some() || under.is_some() => line,
        PillPlace::Over(_) if matches!(prompt.body, ShapeBody::Catalog { mana: None, .. }) => {
            all_lines(asks, subtitle, below_scale, (bounds.width, line), slots)
        }
        // A shrunk subtitle takes less than the lines the estimate allowed for.
        _ if below_scale < 1.0 => line,
        // A heading wrapped beside the life orb has room for more lines than its words may take.
        PillPlace::Over(_) => bounds.height.min(height),
        _ => height,
    })
    .background(color::PANEL)
    // A pill of two lines keeps the ends of one, rounding only its corners.
    .radius(line / 2.0)
    .passes(true);
    pill.style.padding = [padding / 2.0, padding, padding / 2.0, padding];
    pill.anchor = Some(if under.is_some() {
        Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO)
    } else {
        anchor(between, place, squeezed.is_some(), bounds)
    });
    (pill, bounds)
}

/// The left edge of a pill `height` tall from `x` to `end` at `place`. Over the viewer's strip it
/// starts right of the badges at the table's left edge that it would run under, such as their
/// dungeon's, unless that leaves less than `min_width`.
fn right_of_badges(
    place: PillPlace,
    (x, end): (f32, f32),
    height: f32,
    min_width: f32,
    slots: &PromptSlots<'_>,
) -> f32 {
    let PillPlace::Over(foot) = place else {
        return x;
    };
    let bounds = rect(x, foot - height, end - x, height);
    let clear = (slots.scene.into_iter())
        .flat_map(|scene| scene.group(Group::Badges))
        .filter(|&badge| intersection(badge, bounds).is_some())
        .filter(|badge| badge.centre().x < bounds.centre().x)
        .map(|badge| badge.right() + slots.metrics.asked_gap)
        .fold(bounds.x, f32::max);
    if bounds.right() - clear >= slots.metrics.button_min_width.max(min_width) {
        clear
    } else {
        bounds.x
    }
}

/// The pill's title and the line under it, with their text scaled: the line under by
/// `below_scale`, then both by `shrunk` where they were squeezed in. `one_line` keeps the title
/// on one line.
fn scaled(
    mut title: Element,
    mut below: Option<Element>,
    one_line: bool,
    (below_scale, shrunk): (f32, Option<f32>),
) -> (Element, Option<Element>) {
    title.style.fit = one_line;
    if let Some(words) = &mut below {
        words.style.text.size *= below_scale;
    }
    if let Some(scale) = shrunk {
        for words in std::iter::once(&mut title).chain(&mut below) {
            words.style.text.size *= scale;
        }
    }
    (title, below)
}

/// The height of all the lines the words of a pill `width` wide take, which wrapping can make
/// more than its placement counted. A chooser's list stops above the pill, so there the pill says
/// this height. `subtitle` is the line under the title `asks` as `pill` measured it, shrunk by
/// `scale`, and `line` is the height of one title line with the pill's padding.
fn all_lines(
    asks: &str,
    subtitle: Option<(&str, f32, f32)>,
    scale: f32,
    (width, line): (f32, f32),
    slots: &PromptSlots<'_>,
) -> f32 {
    let padding = slots.metrics.pill_padding;
    let asked = lines(Some(asks), slots.metrics.pill_text, width, slots) * (line - padding);
    let under = subtitle.map_or(0.0, |(text, size, below_line)| {
        if scale < 1.0 {
            below_line * scale
        } else {
            below_line * lines(Some(text), size, width, slots)
        }
    });
    padding + (asked + under) * slots.font_scale
}

/// Where the pill stands by its box `bounds`: centred in the room `between` two cards, or else
/// by the corner its `place` and words call for.
fn anchor(between: Option<Rect>, place: PillPlace, squeezed: bool, bounds: Rect) -> Anchor {
    match (between, place) {
        (Some(gap), _) => Anchor::Point(
            Vec2::new(bounds.x, gap.y + gap.height / 2.0),
            Vec2::new(0.0, 0.5),
        ),
        // The box is as tall as the estimated lines, which can be more than the words take.
        (None, _) if squeezed => Anchor::Point(
            Vec2::new(bounds.x, bounds.y + bounds.height / 2.0),
            Vec2::new(0.0, 0.5),
        ),
        (None, PillPlace::Over(_)) => Anchor::Point(Vec2::new(bounds.x, bounds.bottom()), Vec2::Y),
        (None, _) => Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO),
    }
}

/// How much to shrink the line under a title so that it stays on one line in a pill `width`
/// wide, where the phase button narrowed the pill: a second line would raise the pill into the
/// opponent's name. One where the line fits as it is, or where it would shrink under the least
/// text size the profile allows.
fn one_line_scale(subtitle: &str, size: f32, width: f32, slots: &PromptSlots) -> f32 {
    let inner = width - 2.0 * slots.metrics.pill_padding;
    let needed = slots.metrics.text_width(subtitle, size * slots.font_scale);
    let scale = inner / needed;
    if scale < 1.0 && scale * size * slots.font_scale >= slots.text_points {
        scale
    } else {
        1.0
    }
}

/// Where the pill holding `words`, a question and the line under it with its size, stands on a
/// table that is not shaded. Where no line across the screen clears the cards, it is fitted in
/// beside them (`beside::place`), and the font scale its words take there is given too: the
/// player's, or the largest below it that leaves the stack uncovered. The pill would stand at
/// `preferred`. `least` is the width of the question's longest word, and that of a pill which holds
/// the longest word of either.
fn on_table(
    scene: &PlacementScene,
    slots: &PromptSlots<'_>,
    controls: &beside::Controls,
    words: (&str, Option<(&str, f32)>),
    preferred: Rect,
    (word_width, min_width): (f32, f32),
) -> (Rect, Option<f32>) {
    let needed = slots.pill_width(words.0);
    let clear = pill_slot(scene, slots, words, (preferred, needed), word_width);
    if clear.is_none() {
        // A question with no line under it may shrink further, down to the least text size, as in
        // a locale whose reminder text runs long. A question of many lines is tried only where no
        // text size leaves room for a shorter one.
        let subtitle = words.1.is_some();
        let floor = slots.text_points / slots.metrics.pill_text;
        let further = Some(floor).filter(|&scale| !subtitle && scale < slots.font_scale);
        let fitted = beside::LINES.into_iter().find_map(|lines| {
            text_scales(slots, subtitle)
                .chain(further)
                .find_map(|scale| {
                    let least = min_width * scale / slots.font_scale;
                    let room = beside::place(scene, slots, controls, words, (least, scale), lines)?;
                    Some((room, Some(scale)))
                })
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

/// The font scales the pill's words may take, the player's own first and then the smaller ones
/// that the profile allows where the player's leaves no room. None takes the pill's least type,
/// which is the line under the title where the pill has a `subtitle`, below the least text size
/// the phone allows.
pub(super) fn text_scales(slots: &PromptSlots<'_>, subtitle: bool) -> impl Iterator<Item = f32> {
    let own = slots.font_scale;
    let title = slots.metrics.pill_text;
    let least = if subtitle {
        title.min(slots.subtitle_size())
    } else {
        title
    };
    let readable = slots.text_points / least;
    let smaller = slots.metrics.pill_smaller_text.into_iter();
    std::iter::once(own)
        .chain(smaller.filter(move |&scale| scale < own && scale >= readable - f32::EPSILON))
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
    .chain(scene.controls())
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
            // The words end before the phase button, where the profile puts it in the corner.
            let width = slots
                .phase_corner
                .map(|corner| (corner, corner.x - gap - slots.bar.x))
                .filter(|(corner, width)| y < corner.bottom() && y + tall(*width) > corner.y)
                .map_or(slots.bar.width, |(_, width)| width);
            rect(slots.bar.x, y, width, height)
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
    obstacles.push(PlacementScene::prompt_toggle_query());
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
pub(super) fn left_of_phase(bounds: Rect, tall: f32, slots: &PromptSlots) -> Rect {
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
pub(super) fn wrapped_lines(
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
