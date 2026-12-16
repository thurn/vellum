//! Settings keeps control hit regions independent from the visible marks.
//! Row labels, headings and the space between them share one glass surface.

use super::Card;
use super::controls::{chevron, label, setting};
use crate::element::{Action, Align, Element, Justify, Position, Shown, column, row, text};
use crate::widgets::{IconId, icons};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// The label and the info target share a column. The target follows the
/// last line after shaping. Its full rectangle is reserved before wrapping.
pub struct Help {
    pub action: Action,
    pub explanation: Option<String>,
}

fn annotation(name: &str, help: &Help) -> Element {
    // The target has no face of its own: under the pointer or the focus
    // only the glyph turns violet, with no lit rim around it.
    let mut info = Element::new(Role::Button)
        .name(&format!("{name} info"))
        .width(size::AMETHYST_TARGET)
        .height(size::AMETHYST_TARGET)
        .shrink(0.0)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .color(if help.explanation.is_some() {
            color::AMETHYST_TEXT
        } else {
            color::AMETHYST_SILVER
        })
        .hover_color(color::AMETHYST_GLOW)
        .selected(help.explanation.is_some())
        .position(Position::Absolute);
    info.shows = Some(Shown::Icon(icons::INFO, icons::BUTTON_SIDE));
    info.press = Some(help.action.clone());
    info
}

pub(super) fn caption(name: &str) -> Element {
    text(name)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
}

fn explain(line: Element, help: Option<Help>) -> Element {
    setting()
        .child(line)
        .children(help.and_then(|h| h.explanation).map(|words| {
            text(&words)
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_HEADING)
                .margin([0.0, 0.0, space::M, 0.0])
        }))
}

pub(super) fn caret(open: bool) -> Element {
    let mut arrow = chevron(open);
    let mut strokes = [gradient::AMETHYST_DOWN, gradient::AMETHYST_UP];
    if open {
        strokes.reverse();
    }
    for (side, ink) in arrow.children.iter_mut().zip(strokes) {
        side.style.background_image = vec![ink];
    }
    arrow
}

fn tick() -> Element {
    super::controls::mark().scale(ratio::AMETHYST_TICK_SCALE)
}

pub(super) fn square(checked: bool) -> Element {
    let (fill, edge, shade) = if checked {
        (
            gradient::AMETHYST_CHECKED,
            color::AMETHYST_HEADING,
            shadow::AMETHYST_LIT.to_vec(),
        )
    } else {
        (
            gradient::AMETHYST_EMPTY,
            color::AMETHYST_RIM,
            shadow::AMETHYST_INSET.to_vec(),
        )
    };
    row()
        .width(size::AMETHYST_CHECK)
        .height(size::AMETHYST_CHECK)
        .shrink(0.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .radius(space::S)
        .border((edge, size::AMETHYST_HAIRLINE))
        .background_image(vec![fill])
        .box_shadow(shade)
        .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
        .passes(true)
        .children(checked.then(tick))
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
        .height(size::AMETHYST_HAIRLINE)
        .shrink(0.0)
        .background(color::AMETHYST_RULE)
        .passes(true)
}

fn transparent(button: Element) -> Element {
    button
        .background([0; 4])
        .border(([0; 4], 0.0))
        .min_height(size::AMETHYST_TARGET)
        .align_items(Align::Center)
}

pub fn group(title: &str, open: bool) -> Element {
    transparent(Element::new(Role::Button).name(title))
        .surface(MenuSurface::Button)
        .radius(space::S)
        .selected(open)
        .min_height(size::AMETHYST_ROW)
        .child(
            label(title)
                .margin([0.0, 0.0, 0.0, space::M])
                .color(color::AMETHYST_HEADING)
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
            width - size::SLIDER_WIDTH + size::AMETHYST_TARGET
        } else {
            self.field_width()
        };
        self.preference_line(
            name,
            Self::level(name, level, readout, action, field),
            None,
            field,
            size::AMETHYST_ROW,
        )
    }

    pub(super) fn content_width(self) -> f32 {
        self.width - 2.0 * (self.inset() + size::AMETHYST_HAIRLINE)
    }

    pub fn preference_toggle(
        self,
        name: &str,
        checked: bool,
        help: Option<Help>,
        action: Action,
    ) -> Element {
        let width = self.content_width();
        let target = size::AMETHYST_TARGET;
        let right = width - target;
        let room = if self.stacked_fields() {
            right
        } else {
            width / 2.0 + space::S
        };
        let available = room - if help.is_some() { target } else { 0.0 };
        let mut toggle = Element::new(Role::Toggle)
            .name(name)
            .selected(checked)
            .min_height(size::AMETHYST_ROW - size::AMETHYST_HAIRLINE)
            .align_items(Align::Center)
            .justify_content(Justify::SpaceBetween)
            .child(caption(name).width(available).margin([
                space::L - space::S,
                0.0,
                space::L - space::S,
                0.0,
            ]))
            .child(square(checked).margin([0.0, space::S, 0.0, 0.0]))
            .children(help.as_ref().map(|h| annotation(name, h)));
        toggle.press = Some(action);
        explain(toggle, help)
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
        let reserve = if help.is_some() {
            size::AMETHYST_TARGET
        } else {
            0.0
        };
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
            .min_height(height - size::AMETHYST_HAIRLINE)
            .children(help.as_ref().map(|h| annotation(name, h)));
        line.role = Role::Custom("preference");
        explain(line, help)
    }

    pub fn preferences(
        self,
        title: &str,
        close_name: &str,
        close: Action,
        sections: impl IntoIterator<Item = Element>,
    ) -> Element {
        let mut button = Element::new(Role::Button).name(close_name);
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
            first.style.min_height = Some(size::AMETHYST_ROW - space::L);
            first.style.margin[2] = 2.0 * space::S;
        }
        self.assemble_named("settings", header, body, Some(self.scroll_hint()))
    }
}
