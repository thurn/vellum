//! Shared glass, fixed header and scroll indicators on menu cards.
use super::{Card, divider, preferences::caret};
use crate::element::{Align, Element, Justify, Position, Shown, TextAlign, column, row, text};
use crate::widgets::{IconId, icons};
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

    /// Redraws an icon button for the header: the caller's icon in a small silver rim.
    fn header_button(mut button: Element) -> Element {
        // Retain the caller's message, focus identity and dismissal policy.
        // The painted rim stays inside the pointer target.
        let icon = match button.shows.take() {
            Some(Shown::Icon(icon, _)) => icon,
            _ => icons::CLOSE,
        };
        button.style.surface = None;
        button.style.box_shadow.clear();
        let button = button
            .background([0; 4])
            .border(([0; 4], 0.0))
            .align_items(Align::Center)
            .width(size::ICON_BUTTON)
            .height(size::ICON_BUTTON)
            .justify_content(Justify::Center)
            .shrink(0.0);
        button.child(Self::rimmed(icon))
    }

    /// Small silver rim for a larger dismiss target, including notices.
    #[must_use]
    pub fn close_mark() -> Element {
        Self::rimmed(icons::CLOSE)
    }

    /// The silver rim of a header button, around `icon`, inside a larger target.
    fn rimmed(icon: IconId) -> Element {
        let side = size::ICON_BUTTON - space::M;
        let mut x = row()
            .width(side)
            .height(side)
            .radius(side / 2.0)
            .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
            .background(color::AMETHYST_PANEL)
            .color(color::AMETHYST_TEXT)
            .box_shadow(shadow::AMETHYST_INSET.to_vec())
            .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
            .passes(true);
        x.shows = Some(Shown::Icon(icon, icons::BUTTON_SIDE));
        x.shrink(0.0)
    }

    /// The title stays centered with or without a dismissal action. A spacer on the left as
    /// wide as the buttons on the right keeps it centered.
    pub(super) fn masthead(
        self,
        title: &str,
        tool: Option<Element>,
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
        let buttons = usize::from(tool.is_some()) + usize::from(close.is_some());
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
            .children(tool.map(Self::header_button))
            .children(close.map(Self::header_button))
            .child(light)
            .margin([0.0, 0.0, space::L, 0.0])
    }

    pub(super) fn reflect(self, panel: &mut Element) {
        let inset = size::AMETHYST_GLASS_INSET;
        let pane = row()
            .position(Position::Absolute)
            .inset([Some(inset); 4])
            .radius(size::AMETHYST_RADIUS)
            .passes(true)
            .background(color::AMETHYST_GLASS_TINT);
        let mut pane = pane;
        for (upper, gradient) in [
            (true, gradient::AMETHYST_STREAK),
            (false, gradient::AMETHYST_BOUNCE),
        ] {
            let edge = upper.then_some(0.0);
            let far = (!upper).then_some(0.0);
            pane = pane.child(
                row()
                    .position(Position::Absolute)
                    .width(self.width * ratio::AMETHYST_STREAK_WIDTH)
                    .height(self.height * ratio::AMETHYST_STREAK_HEIGHT)
                    .inset([edge, far, far, edge])
                    .background_image(vec![gradient]),
            );
            let y = self.height * ratio::AMETHYST_CATCH_RADIUS;
            let x = self.width * ratio::AMETHYST_CATCH_OFFSET;
            let near = upper.then_some(-y);
            let far = (!upper).then_some(-y);
            pane = pane.child(
                row()
                    .position(Position::Absolute)
                    .width(self.width * ratio::AMETHYST_CATCH_WIDTH)
                    .height(y * 2.0)
                    .inset([near, (!upper).then_some(x), far, upper.then_some(x)])
                    .background_image(vec![gradient::AMETHYST_CATCH]),
            );
        }
        panel.children.insert(0, pane);
    }
}
