//! Builds the debug console overlay's element tree for desktop and phone layouts.
//!
//! Desktop: drops down from the top and covers 40% of the window height, or 85% once the player
//! expands it, with an Expand or Shrink button over the scrollable transcript and the input line
//! under it. Tab puts each candidate in the input line in turn, like zsh's menu completion, and
//! while several candidates match, a row above the line lists all of them with the current one
//! marked.
//! Phone: sits above the keyboard inside the safe area, with a horizontal strip of tappable
//! (>= 40 pt) completions above the input field, since a phone has no Tab key.
//!
//! The input line is a text field only so that input methods and a phone's keyboard have
//! somewhere to type: `vellum_console::LineEditor` holds the line, and the field shows its text,
//! syntax colors, dim ghost text and caret.

use glam::Vec2;
use kit_base::tokens::{color, type_style};
use kit_frame::frame::Role;
use kit_text::text::{Span as TextSpan, TypeStyle};
use kit_ui::element::{Align, Anchor, Element, Justify, LayerDepth, Overflow, column, row, text};
use kit_ui::widgets::{FieldState, field};
use vellum_console::{CompletionMenu, Line, TokenClass};

use super::{CONSOLE_INPUT_FIELD, CONSOLE_SCROLLBACK, Message, State};

/// The overlay's background panel: dark translucent surface from Vellum's palette.
const PANEL_BG: [u8; 4] = [22, 20, 18, 244];
/// Background of an unselected phone completion chip.
const CHIP_BG: [u8; 4] = [42, 39, 35, 255];
/// Subtle divider line between console sections.
const DIVIDER: [u8; 4] = [74, 68, 58, 255];

/// Share of the window height the console covers on regular (non-compact) layouts.
const REGULAR_HEIGHT_SHARE: f32 = 0.40;
/// Share of the window height the expanded console covers, leaving a strip of the table visible
/// so the player can still see what the game is doing.
const TALL_HEIGHT_SHARE: f32 = 0.85;
/// Minimum touch target side on compact layouts (`checks.target_points`).
const COMPACT_TOUCH_TARGET: f32 = 40.0;

/// The console's text style. No monospace font is bundled in `kit_base/fonts/` yet, so the
/// console uses the bundled `OpenSans` field face (`type_style::FIELD`) at a compact size.
const CONSOLE_TEXT: TypeStyle = TypeStyle {
    size: 13.5,
    line_height: 1.35,
    ..type_style::FIELD
};

/// The Expand or Shrink button's label.
const SIZE_BUTTON_TEXT: TypeStyle = TypeStyle {
    size: 12.0,
    line_height: 1.25,
    ..type_style::FIELD
};

/// Maps each `vellum_console::TokenClass` to a distinct color from Vellum's palette.
#[must_use]
pub(super) const fn token_color(class: TokenClass) -> [u8; 4] {
    match class {
        TokenClass::Verb => color::STREAK_WHITE,
        TokenClass::Keyword => color::STREAK_BLUE,
        TokenClass::Number => color::STREAK_GREEN,
        TokenClass::ObjectRef => color::OBJECT_REF,
        TokenClass::Flag => color::CRESCENT,
        TokenClass::String => color::STREAK_COLORLESS,
        TokenClass::Error => color::STREAK_RED,
        // Ghost text is a suggestion, not typed text, so it is as faint as a placeholder.
        TokenClass::Ghost => color::TEXT_FAINT,
        TokenClass::Plain => color::TYPE,
    }
}

/// Inputs needed to render the console overlay.
pub(super) struct ViewInput<'a> {
    pub window: game_table::table::Window,
    pub compact: bool,
    /// Whether the desktop panel is expanded (`State::tall`).
    pub tall: bool,
    /// The Expand or Shrink button's label.
    pub size_label: String,
    pub placeholder: String,
    pub reverse_search_prefix: Option<String>,
    pub input_spans: Vec<vellum_console::Span>,
    pub ghost: Option<String>,
    pub completion: Option<&'a CompletionMenu>,
}

/// Composes the console overlay above `under` (which may be a screen, a sheet such as the bug
/// report, or `None`).
#[must_use]
pub(super) fn compose(under: Option<Element>, overlay: Element) -> Element {
    match under {
        Some(screen) => screen.children([overlay]),
        None => column()
            .name("frozen screen")
            .background([0; 4])
            .border(([0; 4], 0.0))
            .grow(1.0)
            .align_self(Align::Stretch)
            .children([overlay]),
    }
}

/// Builds the full-window foreground modal overlay containing the console panel.
#[must_use]
pub(super) fn overlay(state: &State, input: &ViewInput<'_>) -> Element {
    let w = input.window.size.width;
    let h = input.window.size.height;
    let safe = input.window.visible_insets();

    let panel = if input.compact {
        compact_panel(state, input, w, h, safe)
    } else {
        regular_panel(state, input, w, h, safe)
    };

    let mut root = column()
        .name("console")
        .modal()
        .background([0; 4])
        .border(([0; 4], 0.0))
        .width(w)
        .height(h)
        .children([panel]);
    root.layer_depth = LayerDepth::Foreground;
    root.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
    root
}

fn regular_panel(
    state: &State,
    input: &ViewInput<'_>,
    w: f32,
    h: f32,
    safe: kit_ui::input::Insets,
) -> Element {
    let share = if input.tall {
        TALL_HEIGHT_SHARE
    } else {
        REGULAR_HEIGHT_SHARE
    };
    let panel_height = (h * share).round().max(180.0).min(h);
    let mut children = vec![size_button(&input.size_label), scrollback_area(state)];
    if let Some(menu) = input.completion
        && !menu.items.is_empty()
    {
        children.push(completion_strip(menu, w - 24.0, false));
    }
    children.push(input_row(state, input, false));

    let mut panel = column()
        .name("console panel")
        .background(PANEL_BG)
        .border((DIVIDER, 1.0))
        .width(w)
        .height(panel_height)
        .gap(6.0)
        .children(children);
    panel.style.padding = [8.0 + safe.top, 12.0 + safe.right, 8.0, 12.0 + safe.left];
    panel.style.overflow = Overflow::Clip;
    panel
}

fn compact_panel(
    state: &State,
    input: &ViewInput<'_>,
    w: f32,
    h: f32,
    safe: kit_ui::input::Insets,
) -> Element {
    let usable_w = (w - safe.left - safe.right).max(200.0);
    let usable_h = (h - safe.top - safe.bottom).max(160.0);
    // Sit inside the safe area above the keyboard, covering up to 55% of usable height so the
    // table remains recognizable beneath while leaving plenty of room for scrollback, the
    // >= 40pt completion strip, and the >= 40pt input field.
    let panel_height = (usable_h * 0.55).round().max(200.0).min(usable_h);

    let mut children = Vec::with_capacity(3);
    children.push(scrollback_area(state));
    if let Some(menu) = input.completion
        && !menu.items.is_empty()
    {
        children.push(completion_strip(menu, usable_w - 16.0, true));
    }
    children.push(input_row(state, input, true));

    let mut panel = column()
        .name("console panel")
        .background(PANEL_BG)
        .border((DIVIDER, 1.0))
        .width(usable_w)
        .height(panel_height)
        .padding(8.0)
        .gap(6.0)
        .children(children);
    panel.style.overflow = Overflow::Clip;
    panel.anchor = Some(Anchor::Point(Vec2::new(safe.left, safe.top), Vec2::ZERO));
    panel
}

fn scrollback_area(state: &State) -> Element {
    let lines: Vec<Element> = state
        .scrollback
        .iter()
        .enumerate()
        .map(|(idx, line)| scrollback_line(idx, line))
        .collect();
    let mut area = column()
        .name(CONSOLE_SCROLLBACK)
        .grow(1.0)
        .align_self(Align::Stretch)
        .gap(2.0)
        .children(lines);
    area.style.padding = [2.0, 4.0, 2.0, 4.0];
    area.style.min_height = Some(0.0);
    area.style.overflow = Overflow::ScrollY;
    area
}

fn scrollback_line(idx: usize, line: &Line) -> Element {
    let (plain, spans) = build_text_spans(&line.spans, None);
    let line_id = (idx + 1).to_string();
    let mut el = text(&plain)
        .name(&line_id)
        .style(CONSOLE_TEXT)
        .color(token_color(TokenClass::Plain));
    el.spans = spans;
    el.style.align_self = Some(Align::Stretch);
    el
}

fn input_row(state: &State, input: &ViewInput<'_>, compact: bool) -> Element {
    let (display_text, spans, caret) = if let Some(rs) = state.editor.reverse_search() {
        let matched = rs
            .matched_index
            .and_then(|idx| state.editor.history().entries().get(idx))
            .map_or("", String::as_str);
        let prefix = input.reverse_search_prefix.as_deref().unwrap_or("");
        let full = format!("{prefix}{matched}");
        let mut s = Vec::new();
        if !prefix.is_empty() {
            s.push(TextSpan {
                range: 0..prefix.len() as u32,
                style: CONSOLE_TEXT,
                color: Some(token_color(TokenClass::Flag)),
            });
        }
        if !matched.is_empty() {
            s.push(TextSpan {
                range: prefix.len() as u32..full.len() as u32,
                style: CONSOLE_TEXT,
                color: Some(token_color(TokenClass::Plain)),
            });
        }
        (full, s, prefix.len() as u32)
    } else {
        let buffer = state.editor.buffer();
        let show_ghost = state.editor.cursor() == buffer.len();
        let ghost = if show_ghost {
            input.ghost.as_deref()
        } else {
            None
        };
        let (full, s) = build_text_spans(&input.input_spans, ghost);
        (full, s, state.editor.cursor() as u32)
    };

    let field_state = FieldState {
        text: display_text.clone(),
        caret,
        selection: None,
        placeholder: input.placeholder.clone(),
    };
    let mut el = field(CONSOLE_INPUT_FIELD, &field_state);
    el.style.text = CONSOLE_TEXT;
    el.style.align_self = Some(Align::Stretch);
    el.style.shrink = 0.0;
    if compact {
        el.style.min_height = Some(COMPACT_TOUCH_TARGET);
        el.style.padding = [8.0, 10.0, 8.0, 10.0];
    } else {
        el.style.min_height = Some(32.0);
        el.style.padding = [6.0, 10.0, 6.0, 10.0];
    }
    if !display_text.is_empty() {
        el.text = Some(display_text);
        el.spans = spans;
        el.style.color = Some(token_color(TokenClass::Plain));
    }
    el
}

/// The Expand or Shrink button, at the panel's top right corner.
fn size_button(label: &str) -> Element {
    let mut button = Element::new(Role::Button)
        .name("console size")
        .style(SIZE_BUTTON_TEXT)
        .color(token_color(TokenClass::Plain))
        .background(CHIP_BG)
        .border((DIVIDER, 1.0))
        .on_press(Message::ToggleTall);
    button.text = Some(label.to_owned());
    button.style.align_self = Some(Align::End);
    button.style.align_items = Some(Align::Center);
    button.style.justify_content = Some(Justify::Center);
    button.style.padding = [3.0, 10.0, 3.0, 10.0];
    button.style.radius = 4.0;
    button.style.shrink = 0.0;
    button
}

/// The row of candidates above the input line. On a phone the chips are touch targets; on the
/// desktop they are smaller, and the current candidate has the highlighted background.
fn completion_strip(menu: &CompletionMenu, max_width: f32, compact: bool) -> Element {
    let touch = if compact { COMPACT_TOUCH_TARGET } else { 0.0 };
    let selected = menu.selected.unwrap_or(0);
    let total = menu.items.len();
    // Show a window of tappable >= 40pt chips starting near the selected item so it fits inside
    // the phone's width without overflowing or clipping.
    let gap = 6.0;
    let mut used = 0.0_f32;
    let mut chips = Vec::new();
    let start = selected.min(total.saturating_sub(1));
    // First include from `start` forward, then if room remains, prepend earlier items.
    let mut indices = Vec::new();
    for (idx, item) in menu.items.iter().enumerate().skip(start) {
        let est = estimate_chip_width(&item.text);
        let needed = if indices.is_empty() { est } else { gap + est };
        if !indices.is_empty() && used + needed > max_width {
            break;
        }
        used += needed;
        indices.push(idx);
    }
    for idx in (0..start).rev() {
        let est = estimate_chip_width(&menu.items[idx].text);
        if used + gap + est > max_width {
            break;
        }
        used += gap + est;
        indices.insert(0, idx);
    }

    for idx in indices {
        let item = &menu.items[idx];
        let is_selected = menu.selected == Some(idx);
        let mut chip = Element::new(Role::Button)
            .name(&item.text)
            .style(CONSOLE_TEXT)
            .color(if is_selected {
                token_color(TokenClass::Verb)
            } else {
                token_color(TokenClass::Plain)
            })
            .background(if is_selected {
                color::MENU_ACTIVE
            } else {
                CHIP_BG
            })
            .border((if is_selected { color::METAL } else { DIVIDER }, 1.0))
            .on_press(Message::PickCompletion(idx));
        chip.text = Some(item.text.clone());
        chip.style.align_items = Some(Align::Center);
        chip.style.justify_content = Some(Justify::Center);
        chip.style.padding = if compact {
            [8.0, 12.0, 8.0, 12.0]
        } else {
            [3.0, 10.0, 3.0, 10.0]
        };
        chip.style.min_width = Some(touch);
        chip.style.min_height = Some(touch);
        chip.style.radius = 6.0;
        chip.style.shrink = 0.0;
        chips.push(chip);
    }

    let mut strip = row()
        .name("console completions")
        .gap(gap)
        .align_self(Align::Stretch)
        .children(chips);
    strip.style.align_items = Some(Align::Center);
    strip.style.overflow = Overflow::Clip;
    strip
}

fn estimate_chip_width(label: &str) -> f32 {
    // Conservative width estimate for OpenSans 13.5pt + 24pt horizontal padding + 2pt border.
    ((label.len() as f32) * 8.5 + 28.0).max(COMPACT_TOUCH_TARGET)
}

fn build_text_spans(
    spans: &[vellum_console::Span],
    ghost: Option<&str>,
) -> (String, Vec<TextSpan>) {
    let mut full = String::new();
    let mut out = Vec::with_capacity(spans.len() + usize::from(ghost.is_some()));
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        let start = full.len() as u32;
        full.push_str(&span.text);
        let end = full.len() as u32;
        out.push(TextSpan {
            range: start..end,
            style: CONSOLE_TEXT,
            color: Some(token_color(span.class)),
        });
    }
    if let Some(ghost_text) = ghost
        && !ghost_text.is_empty()
    {
        let start = full.len() as u32;
        full.push_str(ghost_text);
        let end = full.len() as u32;
        out.push(TextSpan {
            range: start..end,
            style: CONSOLE_TEXT,
            color: Some(token_color(TokenClass::Ghost)),
        });
    }
    (full, out)
}
