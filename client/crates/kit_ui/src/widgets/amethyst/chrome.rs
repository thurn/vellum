//! Shared glass, fixed header and scroll indicators on menu cards.
use super::{Card, divider, preferences::caret};
use crate::element::{Align, Element, Justify, Position, TextAlign, column, row, text};
use crate::widgets::{
    IconButtonStyle, IconId, icon_button::rimmed_mark, icon_button_styled, icons,
};
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

impl Card {
    pub(super) fn scroll_hint(self) -> Element {
        let foot = if self.compact {
            space::L
        } else {
            size::AMETHYST_ROW
        };
        let arrow = caret(false)
            .scale(ratio::AMETHYST_HINT_SCALE)
            .passes(true)
            .background_image(vec![gradient::AMETHYST_AURA]);
        let mut tail = column()
            .height(foot)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(arrow);
        tail.role = Role::Custom("scroll hint");
        tail
    }

    pub(super) fn decorate_body(sheet: &mut Element) {
        let rail = row()
            .position(Position::Absolute)
            .width(size::AMETHYST_RULE)
            .radius(size::AMETHYST_RULE / 2.0)
            .background(color::AMETHYST_SOCKET)
            .passes(true);
        let thumb = Element::new(Role::Custom("scrollbar"))
            .name("card scroll")
            .position(Position::Absolute)
            .width(size::AMETHYST_RULE)
            .height(0.0)
            .passes(true)
            .radius(size::AMETHYST_RULE / 2.0)
            .background_image(vec![gradient::AMETHYST_SCROLL])
            .box_shadow(shadow::AMETHYST_LIT.to_vec());
        // Layout puts this pair in the trailing gutter of the viewport.
        sheet.children.extend([rail, thumb]);
    }

    /// A rimmed icon button for a menu card header.
    #[must_use]
    pub fn header_button(icon: IconId, name: &str) -> Element {
        icon_button_styled(icon, name, IconButtonStyle::Header)
    }

    /// Small silver rim for a larger dismiss target, including notices.
    #[must_use]
    pub fn close_mark() -> Element {
        rimmed_mark(icons::CLOSE)
    }

    /// Small silver rim around `icon`, as drawn inside a menu header button.
    #[must_use]
    pub fn header_mark(icon: IconId) -> Element {
        rimmed_mark(icon)
    }

    /// The title stays centered with or without a dismissal action. A spacer on the left as
    /// wide as the buttons on the right keeps it centered.
    pub(super) fn masthead(
        self,
        title: &str,
        tools: impl IntoIterator<Item = Element>,
        close: Option<Element>,
    ) -> Element {
        let style = self.display_type(
            type_style::AMETHYST_SETTINGS_TITLE,
            type_style::AMETHYST_SECTION.size,
        );
        let mut light = divider(self.inset() / 2.0, 0.0);
        light.children[0].style.scale = if self.compact {
            1.0
        } else {
            ratio::AMETHYST_STAR_SCALE
        };
        let gap = if self.compact { space::S } else { space::M };
        let tools: Vec<Element> = tools.into_iter().collect();
        let buttons = tools.len() + usize::from(close.is_some());
        let spacer = buttons as f32 * (size::ICON_BUTTON + gap) - gap;
        row()
            .align_items(Align::Center)
            .min_height(size::AMETHYST_HEADER * self.scale)
            .gap(gap)
            .padding(if self.compact {
                space::S
            } else {
                space::L + space::S
            })
            .children(
                // A narrow card drops the spacer so the title keeps legible type.
                (buttons > 0
                    && self.width - 2.0 * spacer
                        >= size::AMETHYST_TITLE_ROOM - 2.0 * size::ICON_BUTTON)
                    .then(|| row().width(spacer).shrink(0.0)),
            )
            .child(
                text(title)
                    .style(style)
                    .margin([space::S, 0.0, 0.0, 0.0])
                    .drop_shadow(shadow::OPENING_TITLE.to_vec())
                    .text_align(TextAlign::Center)
                    .color(color::AMETHYST_TEXT)
                    .fit(true)
                    .min_width(0.0)
                    .basis(0.0)
                    .grow(1.0),
            )
            .children(tools)
            .children(close)
            .child(light)
            .margin([0.0, 0.0, space::L, 0.0])
    }

    /// Tints the glass inside the rim. It carries no reflection or highlight of its own: the
    /// pointer's light is the only light on Amethyst surfaces.
    pub(super) fn glaze(panel: &mut Element) {
        let inset = size::AMETHYST_GLASS_INSET;
        let pane = row()
            .position(Position::Absolute)
            .inset([Some(inset); 4])
            .radius(size::AMETHYST_RADIUS)
            .passes(true)
            .background(color::AMETHYST_GLASS_TINT);
        panel.children.insert(0, pane);
    }
}
