//! A dropdown keeps the selected value on the field while the player
//! considers a different row. Only the owner's action changes the value.

use super::Card;
use super::controls::{field_face, mark};
use super::preferences::caret;
use crate::element::{
    Action, Align, Anchor, Element, Justify, Overflow, Presence, Timing, column, row, text,
};
use crate::widgets::MenuRow;
use glam::Vec2;
use kit_base::paint::MenuSurface;
use kit_base::pose::Curve;
use kit_base::tokens::{color, duration, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// How a dropdown's arrow turns as its list opens. The list itself has no entrance.
pub(super) const OPEN: Timing = Timing::new(duration::AMETHYST_LIST_OPEN, 0.0, Curve::EASE_OUT);
/// How a dropdown's list closes, fading as it slides back into its field. It has no entrance:
/// the list is drawn in place by the frame that answers the click, so a player who pressed the
/// field never waits for it to fade in.
pub(super) const CLOSE: Timing = Timing::new(duration::AMETHYST_LIST_CLOSE, 0.0, Curve::EASE_IN);

/// A list that goes back into its field's edge: transparent, and moved toward the field by the
/// gap between them, so that its top ends at the field's bottom edge. The offset is up,
/// toward a field above the list; the layer mirrors it for a list that opens above its field.
/// Its rows leave with it rather than fading on their own.
pub(super) fn unfold(timing: Timing) -> Presence {
    Presence {
        opacity: Some(0.0),
        translation: Some(Vec2::new(0.0, -size::AMETHYST_POPUP_GAP)),
        grouped: true,
        ..Presence::new(timing)
    }
}

/// An option has its own action. A missing action explains an unavailable value.
#[must_use]
pub fn option(item: &MenuRow) -> Element {
    let mut choice = Element::new(Role::MenuItem)
        .name(&item.label)
        .selected(item.checked)
        .enabled(item.enabled && item.action.is_some())
        .min_height(size::AMETHYST_TARGET)
        .shrink(0.0)
        .align_items(Align::Center)
        .padding(space::S)
        .gap(space::S)
        .surface(MenuSurface::Button)
        .background(if item.checked {
            color::AMETHYST_SELECTION
        } else {
            [0; 4]
        })
        .border(([0; 4], 0.0))
        .radius(space::S)
        .child(
            text(&item.label)
                .style(type_style::AMETHYST_VALUE)
                .color(if item.enabled {
                    color::AMETHYST_TEXT
                } else {
                    color::AMETHYST_SILVER
                })
                .grow(1.0)
                .basis(0.0)
                .min_width(0.0),
        )
        .children(item.checked.then(|| {
            row()
                .width(size::AMETHYST_CHECK)
                .shrink(0.0)
                .justify_content(Justify::Center)
                .child(mark().scale(kit_base::tokens::ratio::AMETHYST_TICK_SCALE))
        }));
    choice.style.padding[3] = space::M;
    choice.press.clone_from(&item.action);
    choice
}

#[must_use]
pub fn list(name: &str, items: &[MenuRow]) -> Element {
    let mut list = column().name(name).children(items.iter().map(option));
    list.role = Role::List;
    list
}

impl Card {
    /// The saved setting carries a trailing check independent of keyboard focus.
    pub fn preference_dropdown(
        self,
        name: &str,
        chosen: &str,
        open: Option<&[MenuRow]>,
        toggle: Action,
        help: Option<super::preferences::Help>,
        font_scale: f32,
    ) -> Element {
        let width = self.preference_width(font_scale);
        let mut field = self.dropdown(name, chosen, open, toggle);
        // Enlarged section names can run underneath a field-width list.
        // Give those choices the full viewport and retain the field heading.
        if font_scale > 1.0
            && let Some(popup) = field.children.iter_mut().find(|e| e.role == Role::List)
        {
            popup.style.width = Some(self.width - 2.0 * size::AMETHYST_HAIRLINE);
            popup.style.padding = [space::M, self.inset(), space::M, self.inset()];
        }
        self.preference_line(
            name,
            field,
            help,
            width,
            size::AMETHYST_ROW + 2.0 * space::S,
        )
    }

    /// The first child of the popup is the field name. Layout clips this
    /// heading when the entire list fits beside its field.
    #[must_use]
    pub fn dropdown(
        self,
        name: &str,
        chosen: &str,
        open: Option<&[MenuRow]>,
        toggle: Action,
    ) -> Element {
        let width = self.preference_width(1.0);
        let mut value = type_style::AMETHYST_VALUE;
        value.weight = 600;
        let mut field = field_face(Element::new(Role::Button).name(name))
            .selected(open.is_some())
            .child(
                text(chosen)
                    .style(value)
                    .color(color::AMETHYST_TEXT)
                    .min_width(0.0)
                    .grow(1.0)
                    .basis(0.0),
            )
            .child(caret(open.is_some()));
        field.style.padding = [space::S, space::L, space::S, space::L];
        field.press = Some(toggle);
        if let Some(items) = open {
            let mut popup = list(name, items)
                .gap(size::AMETHYST_HAIRLINE)
                .surface(MenuSurface::Popup)
                .background(color::AMETHYST_PANEL)
                .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
                .radius(size::AMETHYST_FIELD_RADIUS)
                .box_shadow(shadow::AMETHYST_FACE.to_vec())
                .width(width)
                .overflow(Overflow::ScrollY)
                .padding(space::S);
            popup.children.insert(
                0,
                text(name)
                    .style(type_style::AMETHYST_LABEL)
                    .color(color::AMETHYST_HEADING)
                    .shrink(0.0),
            );
            // Stacked rows put a line of text directly above each field.
            // Inset the options so their text clears those lines at either edge.
            if width >= self.content_width() {
                popup.style.padding[0] = space::M;
                popup.style.padding[2] = space::M;
                popup.style.padding[1] = space::L;
            }
            popup = (popup.child(super::scrollbar())).leave(unfold(CLOSE));
            popup.anchor = Some(Anchor::Dropdown);
            field = field.child(popup);
        }
        field
    }
}
