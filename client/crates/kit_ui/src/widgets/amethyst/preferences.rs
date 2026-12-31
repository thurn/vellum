//! Settings keeps control hit regions independent from the visible marks.
//! Row labels, headings and the space between them share one glass surface.

use super::Card;

/// The name of the settings card.
pub const NAME: &str = "settings";
use super::controls::{chevron, label, setting};
use crate::element::{
    Action, Align, Anchor, Element, Justify, Position, Presence, Timing, column, row, text,
};
use crate::widgets::{
    ButtonStyle, ButtonTone, ButtonWidth, IconButtonStyle, IconId, button_frame,
    icon_button_styled, icons,
};
use kit_base::paint::MenuSurface;
use kit_base::pose::Curve;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// A setting's information button and the card it shows. The label and the
/// button share a column. The button follows the last line after shaping. Its
/// full rectangle is reserved before wrapping.
pub struct Help {
    pub action: Action,
    /// What the card says.
    pub words: String,
    /// Whether a press has pinned the card open.
    pub open: bool,
    /// The label and the press of a `link` under the words, to a web page with the details.
    pub more: Option<(String, Action)>,
}

/// The name of the information button of the row labeled `row`.
#[must_use]
pub fn info_name(row: &str) -> String {
    format!("{row} info")
}

/// Whether `name` is that of an information card (`note`) that an information button
/// (`info_name`) pins open, which the autoplayer never presses.
#[must_use]
pub fn is_info_card(name: &str) -> bool {
    name.strip_suffix(" card")
        .and_then(|of| of.strip_suffix(" info"))
        .is_some_and(|row| !row.is_empty())
}

/// Underlined words that open a web page, as a hyperlink does. The space above and below the
/// words is part of the press target. The words and the line are side by side in a frame,
/// since an element with children draws no text of its own.
#[must_use]
pub fn link(label: &str, press: Action) -> Element {
    let line = type_style::HELP.size * type_style::HELP.line_height;
    let space = (size::TARGET - line) / 2.0;
    let mut words = Element::new(Role::Button)
        .name(label)
        .style(type_style::HELP)
        .color(color::HEADING)
        .hover_color(color::TEXT)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .shrink(0.0);
    words.style.padding = [space, 0.0, space, 0.0];
    words.text = Some(label.to_owned());
    words.press = Some(press);
    row().shrink(0.0).child(words).child(
        row()
            .position(Position::Absolute)
            .inset([None, Some(0.0), Some(space), Some(0.0)])
            .height(size::HAIRLINE)
            .background(color::HEADING)
            .passes(true),
    )
}

/// The information card of the button named `of`, `width` points wide, which
/// a press on the button pins open. It covers the rows under the button
/// instead of adding a row to the list. It is a popup that a second press, a
/// press elsewhere or Escape closes, as a dropdown's list is
/// (`layout::menu`). A press on the card runs `close`, the button's action,
/// too, since a short window can put the card over its button. The words take
/// no press of their own, so only `more`, a link under them, does anything
/// else.
#[must_use]
pub fn note(of: &str, words: &str, close: Action, width: f32, more: Option<Element>) -> Element {
    let words = text(words).style(type_style::HELP).color(color::TEXT);
    let card = match more {
        None => words,
        Some(more) => column()
            .child(words.min_width(0.0).shrink(0.0))
            .child(more.align_self(Align::Start)),
    };
    let mut card = card
        .name(&format!("{of} card"))
        .width(width)
        .shrink(0.0)
        .padding(space::M)
        .surface(MenuSurface::Popup)
        .background(color::CARD_PANEL)
        .border((color::SILVER, size::HAIRLINE))
        .radius(size::FIELD_RADIUS)
        .box_shadow(shadow::FACE.to_vec());
    card.anchor = Some(Anchor::Dropdown);
    card.press = Some(close);
    card
}

/// The information button of the row named `name`, whose card is the row's `width`.
fn annotation(name: &str, help: Help, width: f32) -> Element {
    let name = info_name(name);
    let more = help.more.map(|(label, press)| link(&label, press));
    // The target has no face of its own: under the pointer or the focus
    // only the glyph turns violet, with no lit rim around it.
    let mut info = icon_button_styled(icons::INFO, &name, IconButtonStyle::Bare)
        .color(if help.open {
            color::TEXT
        } else {
            color::SILVER
        })
        .hover_color(color::GLOW)
        .selected(help.open)
        .position(Position::Absolute)
        .children(
            help.open
                .then(|| note(&name, &help.words, help.action.clone(), width, more)),
        );
    info.press = Some(help.action);
    info
}

pub(super) fn caption(name: &str) -> Element {
    text(name)
        .style(type_style::CAPTION)
        .color(color::TEXT)
        .min_width(0.0)
}

/// The arrow on a dropdown's field, which points up while its list is open. The up arrow's
/// strokes are named differently from the down arrow's, so the layer replaces them rather
/// than repainting them: one arrow fades out as the other fades in, in time with the list.
pub(super) fn caret(open: bool) -> Element {
    let mut arrow = chevron(open);
    let mut strokes = [gradient::DOWN, gradient::UP];
    // The up arrow comes as the list opens and goes as it closes; the down arrow the reverse.
    let (name, enter, leave) = if open {
        strokes.reverse();
        ("up", super::options::OPEN, super::options::CLOSE)
    } else {
        ("down", super::options::CLOSE, super::options::OPEN)
    };
    let fade = |timing| Presence {
        grouped: true,
        ..Presence::fade(timing)
    };
    for ((side, ink), end) in arrow
        .children
        .iter_mut()
        .zip(strokes)
        .zip(["left", "right"])
    {
        side.name = format!("{name} {end}");
        side.style.background_image = vec![ink];
        side.style.enter = Some(fade(enter));
        side.style.leave = Some(fade(leave));
    }
    arrow
}

/// The checked fill fades in over the empty one, so the square changes colour as the tick is
/// drawn. A gradient cannot be interpolated by a style transition, so the checked fill is a
/// layer of its own.
fn checked_fill() -> Element {
    let timing = Timing::new(ratio::TICK_MS, 0.0, Curve::LINEAR);
    row()
        .name("checked fill")
        .position(Position::Absolute)
        .inset([Some(0.0); 4])
        .radius(space::S)
        .background_image(vec![gradient::CHECKED])
        .passes(true)
        .enter(Presence::fade(timing))
        .leave(Presence::fade(timing))
}

pub(super) fn square(checked: bool) -> Element {
    let (edge, shade) = if checked {
        (color::HEADING, shadow::LIT.to_vec())
    } else {
        (color::RIM, shadow::INSET.to_vec())
    };
    row()
        .width(size::CHECK)
        .height(size::CHECK)
        .shrink(0.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .radius(space::S)
        .border((edge, size::HAIRLINE))
        .background_image(vec![gradient::EMPTY])
        .box_shadow(shade)
        .parent_highlight_shadow(&shadow::POINTED)
        .passes(true)
        .children(checked.then(checked_fill))
        .child(super::controls::tick_mark(checked).scale(ratio::TICK_SCALE))
}

pub fn heading(icon: IconId, title: &str, rows: impl IntoIterator<Item = Element>) -> Element {
    let mut group = super::section(icon, title).gap(0.0);
    let heading = &mut group.children[0];
    heading.style.gap = space::M;

    for (i, child) in rows.into_iter().enumerate() {
        if i > 0 {
            group.children.push(rule());
        }
        group.children.push(child);
    }
    group
}

pub fn rule() -> Element {
    row()
        .height(size::HAIRLINE)
        .shrink(0.0)
        .background(color::RULE)
        .passes(true)
}

pub fn group(title: &str, open: bool) -> Element {
    button_frame(
        title,
        ButtonStyle::compact(ButtonTone::Ghost, ButtonWidth::Full),
    )
    .surface(MenuSurface::Button)
    .padding(0.0)
    .selected(open)
    .min_height(size::ROW)
    .align_items(Align::Center)
    .child(
        label(title)
            .margin([0.0, 0.0, 0.0, space::M])
            .color(color::HEADING)
            .grow(1.0)
            .min_width(0.0),
    )
    .child(caret(open).margin([0.0, space::M, 0.0, space::M]))
}

impl Card {
    pub fn volume(self, name: &str, level: u8, readout: &str, action: Action) -> Element {
        // On narrow cards with room for two columns, give the track more
        // space than the short caption. Stack them on the smallest cards.
        let width = self.content_width();
        let field = if self.stacked_fields() && width >= 2.0 * size::SLIDER_WIDTH - space::L {
            width - size::SLIDER_WIDTH + size::TARGET
        } else {
            self.field_width()
        };
        self.preference_line(
            name,
            Self::level(name, level, readout, action, field),
            None,
            field,
            size::ROW,
        )
    }

    pub(super) fn content_width(self) -> f32 {
        self.width - 2.0 * (self.inset() + size::HAIRLINE)
    }

    pub fn preference_toggle(
        self,
        name: &str,
        checked: bool,
        help: Option<Help>,
        action: Action,
    ) -> Element {
        let width = self.content_width();
        let target = size::TARGET;
        let right = width - target;
        let room = if self.stacked_fields() {
            right
        } else {
            width / 2.0 + space::S
        };
        let available = room - if help.is_some() { target } else { 0.0 };
        // The information button starts no higher than the last line of a wrapped caption, and
        // is taller than that line. The space under the caption keeps the button's target from
        // reaching past the row and into the next one, and the space above keeps the caption
        // centered.
        let line = type_style::CAPTION.size * type_style::CAPTION.line_height;
        let least = space::L - space::S;
        let gap = if help.is_some() {
            least.max(target - line)
        } else {
            least
        };
        let mut toggle = Element::new(Role::Toggle)
            .name(name)
            .selected(checked)
            .min_height(size::ROW - size::HAIRLINE)
            .align_items(Align::Center)
            .justify_content(Justify::SpaceBetween)
            .child(caption(name).width(available).margin([gap, 0.0, gap, 0.0]))
            .child(square(checked).margin([0.0, space::S, 0.0, 0.0]))
            .children(help.map(|h| annotation(name, h, width)));
        toggle.press = Some(action);
        setting().child(toggle)
    }

    /// Preserve the selected value at the requested text scale. Stack the
    /// field under the label when the value and its caret need both columns.
    pub(super) fn preference_width(self, font_scale: f32) -> f32 {
        let width = self.content_width();
        let minimum = (size::SLIDER_WIDTH - space::S) * font_scale;
        if self.stacked_fields() && width >= 2.0 * minimum {
            width / 2.0
        } else if self.field_width() < minimum {
            width
        } else {
            self.field_width()
        }
    }

    pub(super) fn preference_line(
        self,
        name: &str,
        control: Element,
        help: Option<Help>,
        field: f32,
        height: f32,
    ) -> Element {
        let reserve = if help.is_some() { size::TARGET } else { 0.0 };
        let width = self.content_width();
        let stacked = field >= width;
        let available = if stacked {
            width
        } else {
            width - field - space::M
        };
        let title = caption(name).width(available - reserve).min_height(reserve);
        let row = if stacked {
            column()
                .gap(if help.is_some() { space::M } else { space::S })
                .child(title)
                .child(control.width(field))
                .margin([space::S, 0.0, space::S, 0.0])
        } else {
            row()
                .align_items(Align::Center)
                .justify_content(Justify::SpaceBetween)
                .child(title)
                .child(control.width(field))
        };
        let mut line = row
            .min_height(height - size::HAIRLINE)
            .children(help.map(|h| annotation(name, h, width)));
        line.role = Role::Custom("preference");
        setting().child(line)
    }

    pub fn preferences(
        self,
        title: &str,
        close_name: &str,
        close: Action,
        sections: impl IntoIterator<Item = Element>,
    ) -> Element {
        let mut button = Self::header_button(icons::CLOSE, close_name);
        button.press = Some(close);
        button.dismisses = true;
        let header = self.header(title, button);
        let mut body = self.body().gap(space::L - space::S).children(sections);
        // The lower rays of the star stay entirely above the scroll clip.
        // The opening section needs less leading than a section between rows.
        body.style.padding[0] = 0.0;
        if let Some(first) = body
            .children
            .first_mut()
            .and_then(|section| section.children.first_mut())
        {
            first.style.min_height = Some(size::ROW - space::L);
            first.style.margin[2] = 2.0 * space::S;
        }
        self.assemble_named(NAME, header, body, Some(self.scroll_hint()))
    }
}
