//! A dropdown keeps the selected value on the field while the player
//! considers a different row. Only the owner's action changes the value.

use super::Card;
use super::controls::{chevron, field_face, mark};
use crate::element::{Action, Align, Anchor, Element, Justify, Overflow, column, row, text};
use crate::widgets::MenuRow;
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, shadow, size, space, type_style};
use kit_frame::frame::Role;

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
            color::AMETHYST_PANEL
        })
        .radius(space::S)
        .child(
            row()
                .width(size::AMETHYST_CHECK)
                .shrink(0.0)
                .justify_content(Justify::Center)
                .children(item.checked.then(mark)),
        )
        .child(
            text(&item.label)
                .style(type_style::AMETHYST_VALUE)
                .color(color::AMETHYST_TEXT)
                .grow(1.0)
                .basis(0.0)
                .min_width(0.0),
        );
    choice.press.clone_from(&item.action);
    choice
}

#[must_use]
pub fn list(name: &str, items: &[MenuRow]) -> Element {
    let mut list = column()
        .name(name)
        .gap(space::S)
        .children(items.iter().map(option));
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
        let mut field = self
            .dropdown(name, chosen, open, toggle)
            .selected(open.is_some());
        field.style.padding = [space::S, space::L, space::S, space::L];
        field.children[1] = super::preferences::caret(open.is_some());
        field.children[0].style.text.weight = 600;
        if let Some(popup) = field.children.get_mut(2) {
            popup.style.gap = 0.0;
            // Enlarged section names can run underneath a field-width list.
            // Give those choices the full viewport and retain the field heading.
            if font_scale > 1.0 {
                popup.style.width = Some(self.width - 2.0 * size::AMETHYST_HAIRLINE);
                popup.style.padding = [space::M, self.inset(), space::M, self.inset()];
            } else if width < self.content_width() {
                popup.style.width = Some(width);
                popup.style.padding = [space::S; 4];
            } else {
                popup.style.padding[0] = space::M;
                popup.style.padding[2] = space::M;
            }
            for item in popup
                .children
                .iter_mut()
                .filter(|e| e.role == Role::MenuItem)
            {
                item.children.swap(0, 1);
                item.style.padding[3] = space::M;
                if !item.selected {
                    item.style.background = Some([0; 4]);
                }
            }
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
        let mut field = field_face(Element::new(Role::Button).name(name))
            .child(
                text(chosen)
                    .style(type_style::AMETHYST_VALUE)
                    .color(color::AMETHYST_TEXT)
                    .min_width(0.0)
                    .grow(1.0)
                    .basis(0.0),
            )
            .child(chevron(open.is_some()));
        field.press = Some(toggle);
        if let Some(items) = open {
            let mut popup = list(name, items)
                .surface(MenuSurface::Popup)
                .background(color::AMETHYST_PANEL)
                .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
                .radius(size::AMETHYST_FIELD_RADIUS)
                .box_shadow(shadow::AMETHYST_FACE.to_vec())
                .width(self.field_width())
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
            if self.stacked_fields() {
                popup.style.padding[0] = space::M;
                popup.style.padding[2] = space::M;
            }
            popup.style.padding[1] = space::L;
            popup = popup.child(super::scrollbar());
            popup.anchor = Some(Anchor::Dropdown);
            field = field.child(popup);
        }
        field
    }
}
