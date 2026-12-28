//! The pill that says what a prompt asks on the phone, and where it stands.

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::tokens::{color, type_style};
use kit_scene::Candidate;
use kit_text::text::TypeStyle;
use kit_ui::element::{Align, Anchor, Element, TextAlign, column, text};
use vellum_protocol::prompt::{PromptView, ShapeBody};

use super::piles::{between_piles, under_piles};
use super::{PromptSlots, beside, table_rows};
use crate::hud::placement_scene::{Group, PlacementScene, inset, rect};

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
    let mut height = line + below_line * lines(below_text.as_deref(), below_size, end - x, slots);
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
    let min_width = least_width(asks, below_text.as_deref(), below_size, slots);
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
        let needed = slots.pill_width(asks);
        if matches!(place, PillPlace::Over(_)) {
            let subtitle = below_text.as_deref().map(|text| (text, below_size));
            let ways = crate::prompts::ways(prompt)
                .next()
                .map(|_| ways_size(subtitle, (needed, width), (line, below_line), slots));
            bounds = over_slot(
                scene,
                slots,
                bounds,
                needed,
                min_width,
                controls.dock_left,
                ways,
            );
            if bounds.width < slots.bar.width
                && slots.keep_clear.is_some()
                && let Some(subtitle) = below_text.as_deref()
            {
                below_scale = one_line_scale(subtitle, below_size, bounds.width, slots);
            }
        } else {
            let least = (slots.word_width(asks), min_width);
            (bounds, squeezed) = on_table(scene, slots, controls, words, (bounds, needed), least);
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
        PillPlace::Over(_) => bounds.height,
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

/// `preferred`, narrowed to `beside`, the left and right ends of the room beside the area the pill
/// keeps clear of. Without such room, as with a full-width row of ways to use a card on a short
/// landscape phone, it moves below that area where the two overlap.
fn beside_or_below(slots: &PromptSlots, preferred: Rect, beside: Option<(f32, f32)>) -> Rect {
    if let Some((from, to)) = beside {
        return Rect {
            x: from,
            width: to - from,
            ..preferred
        };
    }
    let gap = slots.metrics.asked_gap;
    match slots.keep_clear {
        Some(words)
            if preferred.y < words.bottom() + gap
                && words.y < preferred.bottom()
                && preferred.x < words.right()
                && words.x < preferred.right() =>
        {
            Rect {
                y: words.bottom() + gap,
                ..preferred
            }
        }
        _ => preferred,
    }
}

/// Held cards shade the battlefield. A casting chooser keeps its heading beside the life orb
/// when moving it above the orb would put the heading over the cards. `ways` is such a heading's
/// least width there and its height over the strip's whole width, which it takes above the orb
/// where that saves a line.
fn over_slot(
    scene: &PlacementScene,
    slots: &PromptSlots,
    preferred: Rect,
    needed: f32,
    min_width: f32,
    dock_left: f32,
    ways: Option<(f32, f32)>,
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
        [
            (left.max(preferred.x), words.x - gap),
            (words.right() + gap, right.min(preferred.right())),
        ]
        .into_iter()
        .find(|(from, to)| to - from >= slots.metrics.button_min_width.max(min_width))
    });
    let preferred = beside_or_below(slots, preferred, beside);
    // When beside is too narrow for the scaled words, the pill moves above the life orb and can
    // use the full strip width so the wrapped instruction stays clear of the pile-ends label.
    let above = if beside.is_none() && slots.keep_clear.is_some() {
        Rect {
            x: slots.asked.x,
            y: orb.y - gap - preferred.height,
            width: slots.asked.width,
            ..preferred
        }
    } else if let Some((_, height)) = ways.filter(|&(_, height)| height < preferred.height) {
        rect(
            slots.asked.x,
            orb.y - gap - height,
            slots.asked.width,
            height,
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
    let beside_orb = ways.into_iter().flat_map(|_| {
        [
            (slots.bar.x, orb.x - gap),
            (orb.right() + gap, preferred.right()),
        ]
        .into_iter()
        .filter_map(move |(left, right)| {
            let width = preferred.width.min(right - left);
            (width >= slots.metrics.button_min_width.max(min_width)).then(|| {
                let x = preferred.x.min(right - width).max(left);
                (
                    "prompt.asked (beside life orb)",
                    candidate(rect(x, preferred.y, width, preferred.height)),
                )
            })
        })
    });
    let below_orb = below_orb_slot(slots, orb, preferred, min_width, dock_left);
    let mut of = vec![orb_query];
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
