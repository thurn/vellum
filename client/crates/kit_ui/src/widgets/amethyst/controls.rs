//! Controls for a menu card. The owner supplies the same typed actions and
//! field state it uses on other screens. Only the presentation changes.

use super::Card;
use crate::element::{
    Align, Element, Justify, Position, Property, Shown, TextAlign, Timing, Transition, column, row,
    text,
};
use crate::widgets::{FieldState, IconButtonStyle, IconId, field, icon_button_styled, icons};
use glam::Vec2;
use kit_base::paint::MenuSurface;
use kit_base::pose::Curve;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// A section moves as a group under Tab and shoulder navigation.
#[must_use]
pub fn section(icon: IconId, title: &str) -> Element {
    let mut mark = Element::new(Role::Icon)
        .width(size::CHECK)
        .height(size::CHECK)
        .shrink(0.0)
        .color(color::HEADING);
    mark.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
    let heading = row()
        .align_items(Align::Center)
        .gap(space::M)
        .min_height(size::ROW)
        .child(mark)
        .child(
            text(title)
                .fit(true)
                .min_width(0.0)
                .style(type_style::SETTINGS_SECTION)
                .color(color::HEADING),
        )
        .child(
            row()
                .grow(1.0)
                .height(size::HAIRLINE)
                .background_image(vec![gradient::RULE]),
        );
    let mut group = column()
        .name(title)
        .gap(space::S)
        .shrink(0.0)
        .child(heading);
    group.role = Role::Custom("section");
    group
}

pub(super) fn setting() -> Element {
    let mut group = column().shrink(0.0);
    group.role = Role::Custom("setting");
    group
}

pub(super) fn label(name: &str) -> Element {
    text(name)
        .style(type_style::CAPTION)
        .color(color::TEXT)
        .min_width(0.0)
}

/// Give the glyph a target of its own even when it sits beside another action.
#[must_use]
pub fn icon(id: IconId, name: &str) -> Element {
    icon_button_styled(id, name, IconButtonStyle::Card)
}

#[must_use]
pub fn info(name: &str, expanded: bool) -> Element {
    icon(icons::INFO, name).selected(expanded)
}

// Animate the box between the endpoints, keeping the pen width constant. Moving
// the rising box up as it grows keeps its lower left corner at the bend.
const fn stroke(duration: f32, delay: f32) -> [Transition; 3] {
    let timing = Timing::new(duration, delay, Curve::LINEAR);
    [
        Transition::new(Property::Width, timing),
        Transition::new(Property::Height, timing),
        Transition::new(Property::Translation, timing),
    ]
}

/// A check for both toggles and selected rows. The longer stroke takes twice
/// as long to draw. Erasing follows the same path in reverse.
#[must_use]
pub fn tick_mark(checked: bool) -> Element {
    const THICKNESS: f32 = size::CHECK * ratio::QUARTER / 2.0;
    const RADIUS: f32 = THICKNESS / 2.0;
    const SHORT: f32 = size::CHECK * ratio::QUARTER - RADIUS;
    const LONG: f32 = SHORT * 2.0;
    const FIRST: f32 = ratio::TICK_MS * SHORT / (SHORT + LONG);
    const REST: f32 = ratio::TICK_MS - FIRST;
    const DOWN: &[Transition] = &stroke(FIRST, 0.0);
    const UP: &[Transition] = &stroke(REST, FIRST);
    const ERASE_UP: &[Transition] = &stroke(REST, 0.0);
    const ERASE_DOWN: &[Transition] = &stroke(FIRST, REST);

    let bend = Vec2::new(RADIUS + SHORT, RADIUS + LONG);
    let leg = |name, origin: Vec2, length, rising, timing| {
        let side = if checked { length } else { 0.0 };
        let mut line = row()
            .name(name)
            .position(Position::Absolute)
            .inset([Some(origin.y), None, None, Some(origin.x)])
            .width(side)
            .height(side)
            .translation(Vec2::new(0.0, if rising { -side } else { 0.0 }))
            .transition(timing)
            .color(color::TEXT);
        line.shows = Some(Shown::Diagonal {
            rising,
            thickness: THICKNESS,
        });
        line
    };
    row()
        .name("mark")
        .shrink(0.0)
        .width(SHORT + LONG + THICKNESS)
        .height(LONG + THICKNESS)
        .child(leg(
            "tick short",
            bend - Vec2::splat(SHORT),
            SHORT,
            false,
            if checked { DOWN } else { ERASE_DOWN },
        ))
        .child(leg(
            "tick long",
            bend,
            LONG,
            true,
            if checked { UP } else { ERASE_UP },
        ))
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
        .min_height(size::ROW)
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .child(caption)
        .child(square)
}

pub(super) fn chevron(open: bool) -> Element {
    let side = size::CHECK * ratio::QUARTER;
    let mut strokes = [gradient::FALL, gradient::RISE];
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

/// Keep device bindings legible without widening the neighboring column.
#[must_use]
pub fn binding(name: &str, value: &str, active: bool) -> Element {
    key_cap(
        name,
        active,
        text(value)
            .style(type_style::BINDING)
            .color(color::TEXT)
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
        .color(color::TEXT);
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
        .min_height(size::TARGET - space::S)
        .padding(space::S)
        .align_items(Align::Center)
        .min_width(0.0)
        .grow(1.0)
        .basis(0.0)
        .passes(true)
        .radius(size::FIELD_RADIUS)
        .background_image(vec![if active {
            gradient::CHECKED
        } else {
            gradient::KEY
        }])
        .border((color::RIM, size::HAIRLINE))
        .parent_highlight_shadow(&shadow::POINTED)
        .child(content);
    Element::new(Role::Button)
        .name(name)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .min_width(0.0)
        .min_height(size::TARGET)
        .align_items(Align::Center)
        .selected(active)
        .child(face)
}

#[must_use]
pub fn text_field(name: &str, state: &FieldState) -> Element {
    field(name, state)
}

impl Card {
    pub(super) fn inset(self) -> f32 {
        (size::TARGET * self.scale).max(space::L)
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

    // On compact screens some rows have room for a second column only
    // without Help. Use one column for the field and popup in both cases.
    pub(super) fn stacked_fields(self) -> bool {
        self.compact || self.stacked()
    }

    pub(super) fn field_width(self) -> f32 {
        let width = self.width - 2.0 * (self.inset() + size::HAIRLINE);
        if self.stacked_fields() {
            width
        } else {
            width * ratio::FIELD_SHARE
        }
    }

    /// Whether two controls would be too narrow side by side in the body.
    #[must_use]
    pub fn stacked(self) -> bool {
        let room = self.width - 2.0 * (self.inset() + size::HAIRLINE);
        room * ratio::FIELD_SHARE < size::SLIDER_WIDTH
    }

    /// In a settings list, wrap long labels in the same column as dropdown labels.
    #[must_use]
    pub fn checkbox(self, name: &str, checked: bool) -> Element {
        if self.stacked_fields() {
            let mut caption = label(name).grow(1.0).basis(0.0);
            caption.style.text.size = type_style::VALUE.size;
            return toggle(name, checked, caption)
                .padding(space::S)
                .gap(space::S);
        }
        let width = self.width - 2.0 * (self.inset() + size::HAIRLINE);
        toggle(name, checked, label(name).width(width / 2.0))
    }

    /// Let translated labels wrap within their half of the row. When a
    /// full control will no longer fit, put it under the label.
    #[must_use]
    pub fn row(self, name: &str, control: Element) -> Element {
        self.preference_line(name, control, None, self.preference_width(1.0), size::ROW)
    }

    /// The readout occupies a fixed column even as the number of digits changes.
    pub(super) fn level(
        name: &str,
        level: u8,
        readout: &str,
        action: crate::element::Action,
        field_width: f32,
    ) -> Element {
        let width = field_width - size::READOUT;
        let track = size::TRACK;
        let thumb = size::SLIDER_THUMB;
        let height = size::TARGET;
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
            .radius(size::FIELD_RADIUS)
            .align_items(Align::Center);
        let rail = row()
            .name("track")
            .width(width)
            .height(track)
            .radius(track / 2.0);
        slider = slider
            .child(
                rail.background(color::SOCKET)
                    .passes(true)
                    .child(fill.background_image(vec![gradient::RAIL])),
            )
            .child(
                knob.background_image(vec![gradient::KNOB])
                    .border((color::TEXT, size::HAIRLINE))
                    .passes(true)
                    .parent_highlight_shadow(&shadow::POINTED)
                    .box_shadow(shadow::LIT.to_vec()),
            );
        slider.focus = true;
        slider.press = Some(action);
        row().align_items(Align::Center).child(slider).child(
            row()
                .width(size::READOUT)
                .shrink(0.0)
                .justify_content(Justify::End)
                .child(
                    text(readout)
                        .style(type_style::VALUE)
                        .color(color::TEXT)
                        .min_width(0.0)
                        .fit(true),
                ),
        )
    }
}
