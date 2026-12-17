//! Controls for a menu card. The owner supplies the same typed actions and
//! field state it uses on other screens. Only the presentation changes.

use super::Card;
use crate::element::{
    Align, Element, Justify, Position, Presence, Shown, TextAlign, Timing, column, row, text,
};
use crate::widgets::{FieldState, IconId, field, icon_button, icons};
use kit_base::paint::MenuSurface;
use kit_base::pose::Curve;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// A section moves as a group under Tab and shoulder navigation.
#[must_use]
pub fn section(icon: IconId, title: &str) -> Element {
    let mut mark = Element::new(Role::Icon)
        .width(size::AMETHYST_CHECK)
        .height(size::AMETHYST_CHECK)
        .shrink(0.0)
        .color(color::AMETHYST_HEADING);
    mark.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
    let heading = row()
        .align_items(Align::Center)
        .gap(space::M)
        .min_height(size::AMETHYST_ROW)
        .child(mark)
        .child(
            text(title)
                .fit(true)
                .min_width(0.0)
                .style(type_style::AMETHYST_SETTINGS_SECTION)
                .color(color::AMETHYST_HEADING),
        )
        .child(
            row()
                .grow(1.0)
                .height(size::AMETHYST_HAIRLINE)
                .background_image(vec![gradient::AMETHYST_RULE]),
        );
    let mut group = column()
        .name(title)
        .gap(space::S)
        .shrink(0.0)
        .child(heading);
    group.role = Role::Custom("section");
    group
}

/// Keeps the explanation and its button outside the action that toggles the setting.
#[must_use]
pub fn with_help(
    control: Element,
    info: Element,
    explanation: Option<&str>,
    stacked: bool,
) -> Element {
    let line = if stacked {
        column()
            .gap(space::S)
            .child(control)
            .child(info.align_self(Align::End))
    } else {
        row()
            .align_items(Align::Center)
            .gap(space::S)
            .child(control.min_width(0.0).grow(1.0).basis(0.0))
            .child(info)
    };
    setting().child(line).children(explanation.map(|words| {
        text(words)
            .style(type_style::AMETHYST_HELP)
            .color(color::AMETHYST_HEADING)
    }))
}

pub(super) fn setting() -> Element {
    let mut group = column().shrink(0.0);
    group.role = Role::Custom("setting");
    group
}

pub(super) fn label(name: &str) -> Element {
    text(name)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
}

/// Give the glyph a target of its own even when it sits beside another action.
#[must_use]
pub fn icon(id: IconId, name: &str) -> Element {
    icon_button(id, name)
        .surface(MenuSurface::Button)
        .background(color::AMETHYST_FIELD)
        .box_shadow(shadow::AMETHYST_FACE.to_vec())
        .color(color::AMETHYST_HEADING)
}

#[must_use]
pub fn info(name: &str, expanded: bool) -> Element {
    icon(icons::INFO, name).selected(expanded)
}

/// The bundled typefaces lack a check glyph. Two diagonal strokes form one
/// mark so an option and a checkbox can show the same saved value.
pub(super) fn mark() -> Element {
    let short = size::AMETHYST_CHECK * ratio::QUARTER;
    mark_row().children(strokes(short))
}

/// The mark of a checkbox that is `checked`. Its two strokes appear one after the other, short
/// end first, as if drawn with a pen, and disappear in the reverse order. The row keeps its
/// size without strokes so the strokes do not move while they come and go. With Reduce Motion
/// on, the layer ignores the timings and the strokes change at once.
pub(super) fn tick_mark(checked: bool) -> Element {
    let short = size::AMETHYST_CHECK * ratio::QUARTER;
    let first = ratio::AMETHYST_TICK_MS * ratio::QUARTER;
    let rest = ratio::AMETHYST_TICK_MS - first;
    let timed = |delay, duration| Timing::new(duration, delay, Curve::LINEAR);
    let [mut short_stroke, mut long_stroke] = strokes(short);
    short_stroke = short_stroke
        .name("tick short")
        .enter(Presence::fade(timed(0.0, first)))
        .leave(Presence::fade(timed(rest, first)));
    long_stroke = long_stroke
        .name("tick long")
        .enter(Presence::fade(timed(first, rest)))
        .leave(Presence::fade(timed(0.0, rest)));
    mark_row()
        .width(short + short * 2.0 - size::AMETHYST_HAIRLINE)
        .height(short * 2.0)
        .children(
            checked
                .then_some([short_stroke, long_stroke])
                .into_iter()
                .flatten(),
        )
}

fn mark_row() -> Element {
    row().name("mark").align_items(Align::End).shrink(0.0)
}

fn strokes(short: f32) -> [Element; 2] {
    let stroke = |side, ink| row().width(side).height(side).background_image(vec![ink]);
    [
        stroke(short, gradient::AMETHYST_FALL),
        stroke(short * 2.0, gradient::AMETHYST_RISE).margin([
            0.0,
            0.0,
            0.0,
            -size::AMETHYST_HAIRLINE,
        ]),
    ]
}

#[must_use]
pub fn checkbox(name: &str, checked: bool) -> Element {
    toggle(name, checked, label(name).grow(1.0).basis(0.0))
}

fn toggle(name: &str, checked: bool, caption: Element) -> Element {
    let square = super::preferences::square(checked);
    Element::new(Role::Toggle)
        .name(name)
        .selected(checked)
        .padding(space::S)
        .gap(space::M)
        .shrink(0.0)
        .min_height(size::AMETHYST_ROW)
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .child(caption)
        .child(square)
}

pub(super) fn chevron(open: bool) -> Element {
    let side = size::AMETHYST_CHECK * ratio::QUARTER;
    let mut strokes = [gradient::AMETHYST_FALL, gradient::AMETHYST_RISE];
    if open {
        strokes.reverse();
    }
    row()
        .name("arrow")
        .shrink(0.0)
        .width(side * 2.0)
        .height(side)
        .children(strokes.map(|ink| row().width(side).height(side).background_image(vec![ink])))
}

#[must_use]
pub fn disclosure(label: &str, open: bool) -> Element {
    super::preferences::group(label, open)
}

/// Keep device bindings legible without widening the neighboring column.
#[must_use]
pub fn binding(name: &str, value: &str, active: bool) -> Element {
    key_cap(
        name,
        active,
        text(value)
            .style(type_style::AMETHYST_BINDING)
            .color(color::AMETHYST_TEXT)
            .text_align(TextAlign::Center)
            .min_width(0.0)
            .grow(1.0)
            .basis(0.0)
            .fit(true),
    )
}

/// A binding shown as the icon `icon` (a controller button), named `label` for readers that
/// cannot see it.
#[must_use]
pub fn binding_icon(name: &str, icon: IconId, label: &str, active: bool) -> Element {
    let side = f32::from(icons::atlas_size(icon));
    let mut glyph = Element::new(Role::Icon)
        .name(label)
        .width(side)
        .height(side)
        .shrink(0.0)
        .color(color::AMETHYST_TEXT);
    glyph.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
    key_cap(
        name,
        active,
        row()
            .grow(1.0)
            .basis(0.0)
            .min_width(0.0)
            .justify_content(Justify::Center)
            .child(glyph),
    )
}

fn key_cap(name: &str, active: bool, content: Element) -> Element {
    // Each cell accepts a full-height tap. Only the inset key cap is lit.
    let face = row()
        .min_height(size::AMETHYST_TARGET - space::S)
        .padding(space::S)
        .align_items(Align::Center)
        .min_width(0.0)
        .grow(1.0)
        .basis(0.0)
        .passes(true)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .background_image(vec![if active {
            gradient::AMETHYST_CHECKED
        } else {
            gradient::AMETHYST_KEY
        }])
        .border((color::AMETHYST_RIM, size::AMETHYST_HAIRLINE))
        .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
        .child(content);
    Element::new(Role::Button)
        .name(name)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .min_width(0.0)
        .min_height(size::AMETHYST_TARGET)
        .align_items(Align::Center)
        .selected(active)
        .child(face)
}

pub(super) fn field_face(element: Element) -> Element {
    element
        .surface(MenuSurface::Field)
        .min_height(size::AMETHYST_TARGET)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
        .background(color::AMETHYST_FIELD)
        .color(color::AMETHYST_TEXT)
        .padding(space::M)
        .gap(space::S)
        .align_items(Align::Center)
        .min_width(0.0)
        .shrink(0.0)
}

#[must_use]
pub fn text_field(name: &str, state: &FieldState) -> Element {
    let edit = field_face(field(name, state)).style(type_style::AMETHYST_VALUE);
    if state.text.is_empty() {
        edit.color(color::AMETHYST_SILVER)
    } else {
        edit
    }
}

impl Card {
    pub(super) fn inset(self) -> f32 {
        (size::AMETHYST_TARGET * self.scale).max(space::L)
    }

    /// A scrollable page with room along the edge for the thumb and focus ring.
    #[must_use]
    pub fn body(self) -> Element {
        let inset = self.inset();
        let mut body = column().gap(space::S);
        body.style.padding = [space::M, inset, space::M, inset];
        body
    }

    #[must_use]
    pub fn footer(self, actions: impl IntoIterator<Item = Element>) -> Element {
        // The buttons sit side by side at their own widths, and wrap onto a second line
        // only when a translation makes them too wide for the card.
        let mut footer = row()
            .name(super::FOOTER)
            .wrap(true)
            .gap(space::M)
            .justify_content(Justify::Center)
            .children(actions);
        footer.style.padding = [space::M, self.inset(), space::L, self.inset()];
        footer
    }

    /// Keep a column for info buttons so adjacent controls share their right edge.
    #[must_use]
    pub fn without_info(self, control: Element) -> Element {
        control.margin([0.0, self.width - self.beside_info().width, 0.0, 0.0])
    }

    /// A field and its popup need the same width when an info button shares the row.
    #[must_use]
    pub fn beside_info(self) -> Self {
        Self {
            width: self.width - size::ICON_BUTTON - space::S,
            ..self
        }
    }

    // On compact screens some rows have room for a second column only
    // without Help. Use one column for the field and popup in both cases.
    pub(super) fn stacked_fields(self) -> bool {
        self.compact || self.stacked()
    }

    pub(super) fn field_width(self) -> f32 {
        let width = self.width - 2.0 * (self.inset() + size::AMETHYST_HAIRLINE);
        if self.stacked_fields() {
            width
        } else {
            width * ratio::AMETHYST_FIELD_SHARE
        }
    }

    /// Whether two controls would be too narrow side by side in the body.
    #[must_use]
    pub fn stacked(self) -> bool {
        let room = self.width - 2.0 * (self.inset() + size::AMETHYST_HAIRLINE);
        room * ratio::AMETHYST_FIELD_SHARE < size::SLIDER_WIDTH
    }

    /// In a settings list, wrap long labels in the same column as dropdown labels.
    #[must_use]
    pub fn checkbox(self, name: &str, checked: bool) -> Element {
        if self.stacked_fields() {
            let mut caption = label(name).grow(1.0).basis(0.0);
            caption.style.text.size = type_style::AMETHYST_VALUE.size;
            return toggle(name, checked, caption)
                .padding(space::S)
                .gap(space::S);
        }
        let width = self.width - 2.0 * (self.inset() + size::AMETHYST_HAIRLINE);
        toggle(name, checked, label(name).width(width / 2.0))
    }

    /// Let translated labels wrap within their half of the row. When a
    /// full control will no longer fit, put it under the label.
    #[must_use]
    pub fn row(self, name: &str, control: Element) -> Element {
        self.preference_line(
            name,
            control,
            None,
            self.preference_width(1.0),
            size::AMETHYST_ROW,
        )
    }

    /// The readout occupies a fixed column even as the number of digits changes.
    pub(super) fn level(
        name: &str,
        level: u8,
        readout: &str,
        action: crate::element::Action,
        field_width: f32,
    ) -> Element {
        let width = field_width - size::AMETHYST_READOUT;
        let track = size::AMETHYST_TRACK;
        let thumb = size::AMETHYST_THUMB;
        let height = size::AMETHYST_TARGET;
        let value = f32::from(level.min(100)) / ratio::PERCENT;
        let centre = (width - thumb) * value;
        let fill = row()
            .name("fill")
            .width(centre + thumb / 2.0)
            .height(track)
            .radius(track / 2.0);
        let knob = row()
            .name("thumb")
            .position(Position::Absolute)
            .inset([Some((height - thumb) / 2.0), None, None, Some(centre)])
            .width(thumb)
            .height(thumb)
            .radius(thumb / 2.0);
        let mut slider = Element::new(Role::Slider)
            .surface(MenuSurface::Field)
            .name(name)
            .width(width)
            .height(height)
            .shrink(0.0)
            .radius(size::AMETHYST_FIELD_RADIUS)
            .align_items(Align::Center);
        let rail = row()
            .name("track")
            .width(width)
            .height(track)
            .radius(track / 2.0);
        slider = slider
            .child(
                rail.background(color::AMETHYST_SOCKET)
                    .passes(true)
                    .child(fill.background_image(vec![gradient::AMETHYST_RAIL])),
            )
            .child(
                knob.background_image(vec![gradient::AMETHYST_KNOB])
                    .border((color::AMETHYST_TEXT, size::AMETHYST_HAIRLINE))
                    .passes(true)
                    .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
                    .box_shadow(shadow::AMETHYST_LIT.to_vec()),
            );
        slider.focus = true;
        slider.press = Some(action);
        row().align_items(Align::Center).child(slider).child(
            row()
                .width(size::AMETHYST_READOUT)
                .shrink(0.0)
                .justify_content(Justify::End)
                .child(
                    text(readout)
                        .style(type_style::AMETHYST_VALUE)
                        .color(color::AMETHYST_TEXT)
                        .min_width(0.0)
                        .fit(true),
                ),
        )
    }
}
