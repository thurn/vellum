//! Compact forms on a menu card. Fields keep their existing actions and focus
//! behavior when placed under a label or beside another field.

use super::Card;
use crate::element::{Align, Element, Justify, Shown, column, row, text};
use crate::widgets::{IconId, icons};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::Role;

/// A surface for related controls inside the scrolling body.
#[must_use]
pub fn group() -> Element {
    column()
        .shrink(0.0)
        .gap(space::L)
        .padding(space::L + space::S)
        .radius(size::AMETHYST_RADIUS)
        .background(color::AMETHYST_GROUP)
        .border((color::AMETHYST_GROUP_RIM, size::AMETHYST_HAIRLINE))
}

/// A decorative mark whose neighboring text supplies its meaning.
#[must_use]
pub fn mark(icon: IconId, side: f32) -> Element {
    let mut mark = Element::new(Role::Icon)
        .width(side)
        .height(side)
        .shrink(0.0)
        .passes(true)
        .color(color::AMETHYST_HEADING);
    mark.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
    mark
}

/// Keep a caption with its control when the form stacks.
#[must_use]
pub fn labeled(label: &str, field: Element) -> Element {
    column()
        .gap(space::S)
        .min_width(0.0)
        .child(
            text(label)
                .style(type_style::AMETHYST_BINDING)
                .color(color::AMETHYST_HEADING)
                .fit(true),
        )
        .child(field)
}

impl Card {
    /// Stack a pair when a half-width field would truncate its value.
    #[must_use]
    pub fn form_pair(self, left: Element, right: Element) -> Element {
        let pair = if self.compact && self.stacked() {
            column().child(left).child(right)
        } else {
            row()
                .child(left.grow(1.0).basis(0.0))
                .child(right.grow(1.0).basis(0.0))
        };
        pair.gap(space::M).shrink(0.0)
    }

    /// The minimum height of a button or form control before its text is measured.
    #[must_use]
    pub fn control_height(self) -> f32 {
        if self.compact {
            size::AMETHYST_TARGET
        } else {
            size::AMETHYST_COMPACT_HEIGHT
        }
    }

    /// Keep the phone's minimum target while fitting desktop controls to one line.
    /// Leave `height` unset so larger text scales or wrapped labels can grow the control.
    #[must_use]
    pub fn compact_control(self, control: Element) -> Element {
        let height = self.control_height();
        let mut control = control
            .min_height(height)
            .min_width(0.0)
            .align_self(Align::Stretch);
        control.style.height = None;
        let inset = if control.field.is_some() {
            ((height - control.style.text.size * control.style.text.line_height) / 2.0
                - size::AMETHYST_HAIRLINE)
                .max(space::S)
        } else {
            space::S
        };
        control.style.padding = [inset, space::M, inset, space::M];
        control
    }

    /// A secondary action with an icon and a caption.
    #[must_use]
    pub fn marked_button(self, icon: IconId, label: &str) -> Element {
        self.compact_control(Element::new(Role::Button).name(label))
            .align_items(Align::Center)
            .shrink(0.0)
            .background(color::AMETHYST_FIELD)
            .radius(size::AMETHYST_FIELD_RADIUS)
            .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
            .justify_content(Justify::Center)
            .gap(space::M)
            .child(mark(icon, space::L))
            .child(
                text(label)
                    .style(type_style::AMETHYST_BINDING)
                    .color(color::AMETHYST_TEXT)
                    .fit(true)
                    .min_width(0.0)
                    .passes(true),
            )
    }

    /// An action without a raised button face.
    #[must_use]
    pub fn text_action(self, icon: IconId, label: &str) -> Element {
        self.compact_control(Element::new(Role::Button).name(label))
            .align_self(Align::Center)
            .background([0; 4])
            .border(([0; 4], 0.0))
            .surface(MenuSurface::Button)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .gap(space::M)
            .child(mark(icon, space::L))
            .child(
                text(label)
                    .style(type_style::AMETHYST_CAPTION)
                    .color(color::AMETHYST_HEADING)
                    .fit(true)
                    .passes(true),
            )
    }
}
