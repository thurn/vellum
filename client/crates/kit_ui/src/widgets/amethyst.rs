//! A front-facing menu card. The same measured box holds the page chrome,
//! the scroll viewport and the interactive controls at every screen size.

mod chrome;
mod controls;
mod dialog;
pub mod form;
mod options;
pub mod preferences;

pub use controls::{binding, binding_icon, checkbox, icon, info, section, text_field, tick_mark};
pub use options::{list, option};

use crate::element::{
    Align, Element, Justify, Overflow, Position, Shown, TextAlign, column, row, text,
};
use crate::widgets::{button, icons, screen::whole_window};
use kit_base::geometry::Window;
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_base::typography::TypeStyle;
use kit_frame::frame::Role;

/// The first action here is the default when the body has no controls.
pub const FOOTER: &str = "menu footer";
/// The scroll position of this region belongs to the current menu page.
pub const BODY: &str = "menu body";

/// The outer rectangle is stable across pages, including pages with a footer.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    window: Window,
    pub width: f32,
    pub height: f32,
    scale: f32,
    compact: bool,
}

impl Card {
    /// Keep fractional points until layout has placed both sides of every edge.
    #[must_use]
    pub fn fit(window: Window, compact: bool) -> Self {
        let safe = window.safe_rect();
        let width = safe.width;
        let height = safe.height;
        let gutter = if width > height {
            size::AMETHYST_SHORT_GUTTER
        } else {
            size::AMETHYST_GUTTER
        };
        let available = height - 2.0 * gutter;
        let limit = if compact {
            available
        } else {
            available.min(height * ratio::AMETHYST_HEIGHT_CAP)
        };
        let height = ((width - 2.0 * gutter) * ratio::AMETHYST_ASPECT)
            .min(limit)
            .max(0.0);
        Self {
            window,
            width: height / ratio::AMETHYST_ASPECT,
            height,
            scale: height / size::AMETHYST_REFERENCE,
            compact,
        }
    }

    fn display_type(self, mut style: TypeStyle, minimum: f32) -> TypeStyle {
        style.size = (style.size * self.scale).max(minimum);
        style.letter_spacing *= self.scale;
        style
    }

    /// A full-width action grows with the text when its label wraps.
    #[must_use]
    pub fn action(self, label: &str) -> Element {
        self.compact_control(button(label))
            .surface(MenuSurface::Button)
            .style(type_style::AMETHYST_ACTION)
            .fit(false)
            .shrink(0.0)
            .radius(self.scale * size::AMETHYST_RADIUS)
            .background(color::AMETHYST_BUTTON)
            .background_image(vec![gradient::AMETHYST_FACE])
            .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
            .box_shadow(shadow::AMETHYST_FACE.to_vec())
            .drop_shadow(shadow::OPENING_TITLE.to_vec())
            .color(color::AMETHYST_TEXT)
    }

    /// A dialog answer keeps its natural width so short answers can share a row.
    /// Long labels wrap within the card even when the footer moves the button to its own row.
    #[must_use]
    pub fn button(self, label: &str) -> Element {
        let mut button = self
            .action(label)
            .style(type_style::AMETHYST_CAPTION)
            .min_width(size::AMETHYST_BUTTON_MIN_WIDTH)
            .max_width(self.content_width())
            .radius(size::AMETHYST_FIELD_RADIUS)
            .align_self(Align::Center);
        button.style.padding[1] = size::AMETHYST_BUTTON_PADDING;
        button.style.padding[3] = size::AMETHYST_BUTTON_PADDING;
        button
    }

    /// The answer a prompt expects: a [`Card::button`] of the same size in the violet, lavender
    /// rimmed style of [`super::primary`], as the mulligan's Keep and the game's New Game use.
    #[must_use]
    pub fn primary_button(self, label: &str) -> Element {
        let mut button = self
            .button(label)
            .background([0; 4])
            .border((color::PRIMARY_RIM, size::AMETHYST_HAIRLINE))
            .color(color::PRIMARY_INK);
        button.primary = true;
        button.style.box_shadow = shadow::PRIMARY.to_vec();
        button.style.background_image = vec![gradient::PRIMARY];
        button
    }

    /// The main menu: the wordmark and divider above a list of actions, all
    /// inside the card's fixed outer size. The list keeps a margin of
    /// `AMETHYST_LIST_MARGIN` gaps above and below it. The wordmark takes what
    /// the list leaves, up to its masthead share, and a shorter list centers in
    /// the rest. The gaps shrink on a short card. Larger labels can use the
    /// spare space above and below the list before it needs to scroll.
    /// `reserved` is the height of any footer attached below the body (such as
    /// an update notice) so the body does not overflow into scrolling when the
    /// footer is appended.
    #[must_use]
    pub fn home<const N: usize>(
        self,
        title: &str,
        actions: [Element; N],
        reserved: f32,
    ) -> Element {
        let count = actions.len() as f32;
        // The gaps between actions, plus the margins above the first and below the last.
        let margins = 2.0 * ratio::AMETHYST_LIST_MARGIN;
        let spaces = (count - 1.0).max(0.0) + margins;
        let room = (self.height - 2.0 * size::AMETHYST_HAIRLINE - reserved).max(0.0);
        let short_header = self.height * ratio::AMETHYST_SHORT_HEADER;
        let list_room = (room - short_header).max(0.0);
        let actions_height = count * self.control_height();
        let gap = self.height * ratio::AMETHYST_ACTION_GAP;
        let gap = ((list_room - actions_height) / spaces).clamp(space::S.min(gap), gap);
        let list = actions_height + (count - 1.0).max(0.0) * gap;
        let top = (room - list - margins * gap)
            .clamp(short_header, self.height * ratio::AMETHYST_MASTHEAD);
        let inset = (self.width * (1.0 - ratio::AMETHYST_ACTION_WIDTH) / 2.0
            - size::AMETHYST_HAIRLINE)
            .max(0.0);
        let safe = self.window.safe_rect();
        let action_inset = if self.compact && safe.width > safe.height {
            inset.min(self.inset())
        } else {
            inset
        };
        let glint = f32::from(icons::BUTTON_SIDE);
        let mut header = column()
            .height(top)
            .min_height(short_header)
            .justify_content(Justify::Center)
            .child(
                text(title)
                    .style(self.display_type(type_style::AMETHYST_WORDMARK, 0.0))
                    .margin([space::L * self.scale, 0.0, 0.0, 0.0])
                    .drop_shadow(shadow::OPENING_COIN_LABEL.to_vec())
                    .color(color::AMETHYST_TEXT)
                    .text_align(TextAlign::Center)
                    .fit(true)
                    .min_width(0.0),
            )
            .child(divider(self.inset(), glint / 2.0).height(2.0 * size::AMETHYST_HAIRLINE));
        header.style.padding = [0.0, inset, glint, inset];
        // Wrapped labels can take room from the wordmark and the gaps before the list scrolls.
        let gap = column().height(gap).min_height(space::S.min(gap));
        let margin = gap.clone().grow(1.0);
        let mut actions = actions.into_iter();
        let mut body = column()
            .max_height(list_room)
            .shrink(0.0)
            .child(margin.clone())
            .children(actions.next())
            .children(actions.flat_map(|action| [gap.clone(), action]))
            .child(margin);
        body.style.padding = [0.0, action_inset, 0.0, action_inset];
        self.assemble_card("start", header, body, None)
    }

    /// Give the close icon a full hit target inside the fixed header.
    #[must_use]
    pub fn header(self, title: &str, close: Element) -> Element {
        self.masthead(title, None, Some(close)).name("menu header")
    }

    /// A header with a title and no close button, for a card the player cannot dismiss without
    /// answering.
    #[must_use]
    pub fn header_titled(self, title: &str) -> Element {
        self.masthead(title, None, None).name("menu header")
    }

    /// A header with one more icon button left of the close button, drawn at the same size.
    #[must_use]
    pub fn header_with(self, title: &str, tool: Element, close: Element) -> Element {
        self.header_tools(title, [tool], close)
    }

    /// A header with one or more icon buttons left of the close button, drawn at the same size.
    #[must_use]
    pub fn header_tools(
        self,
        title: &str,
        tools: impl IntoIterator<Item = Element>,
        close: Element,
    ) -> Element {
        self.masthead(title, tools, Some(close)).name("menu header")
    }

    /// Only the body scrolls. Its padding leaves space for shadows and
    /// navigation rings inside the clip.
    #[must_use]
    pub fn assemble(self, header: Element, body: Element, footer: Option<Element>) -> Element {
        self.assemble_named("start", header, body, footer)
    }

    /// The menu card keeps the screen's own semantic name on other routes.
    #[must_use]
    pub fn assemble_named(
        self,
        name: &str,
        header: Element,
        body: Element,
        footer: Option<Element>,
    ) -> Element {
        self.assemble_card(
            name,
            header.shrink(0.0),
            body.shrink(1.0).basis(0.0),
            footer,
        )
    }

    fn assemble_card(
        self,
        name: &str,
        header: Element,
        body: Element,
        footer: Option<Element>,
    ) -> Element {
        fn has_popup(element: &Element) -> bool {
            element.style.surface == Some(MenuSurface::Popup)
                || element.children.iter().any(has_popup)
        }
        let popup = has_popup(&body);
        let footer = footer.or_else(|| {
            (header.name == "menu header").then(|| {
                self.scroll_hint().height(if self.compact {
                    space::L
                } else {
                    size::AMETHYST_CHECK
                })
            })
        });
        // Keep the viewport stable while the popup owns scrolling.
        let footer = footer.map(|mut element| {
            if popup && element.role == Role::Custom("scroll hint") {
                element.children.clear();
            }
            element
        });
        let mut body = body
            .name(BODY)
            .scroll_fade(if name == preferences::NAME {
                space::L
            } else {
                space::S
            })
            .overflow(Overflow::ScrollY)
            .min_height(0.0)
            .grow(1.0);
        if !popup {
            Self::decorate_body(&mut body);
        }
        let mut panel = column()
            .name("menu")
            .width(self.width)
            .height(self.height)
            .shrink(0.0)
            .surface(MenuSurface::Panel)
            .radius(self.scale * size::AMETHYST_RADIUS)
            .background(color::AMETHYST_PANEL)
            .background_image(vec![gradient::AMETHYST_PANEL])
            .box_shadow(shadow::AMETHYST_PANEL.to_vec())
            .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
            .child(header)
            .child(body)
            .children(footer.map(|element| element.shrink(0.0)));
        Self::glaze(&mut panel);
        let safe = self.window.safe_area;
        let mut root = column()
            .name(name)
            .background([0; 4])
            .border(([0; 4], 0.0))
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(panel);
        root.style.padding = [safe.top, safe.right, safe.bottom, safe.left];
        whole_window(self.window.size, root)
    }
}

/// Reserve the foot of an assembled card for a notice. The body can
/// shrink and scroll while the title and footer keep their touch targets.
pub fn append_notice(root: &mut Element, notice: Element) {
    fn panel(node: &mut Element) -> Option<&mut Element> {
        if node.style.surface == Some(MenuSurface::Panel) {
            return Some(node);
        }
        node.children.iter_mut().find_map(panel)
    }
    if let Some(card) = panel(root) {
        card.children.push(notice.shrink(0.0));
    }
}

/// A tapered divider line with a centered four-point glint, for visual reference specimens.
#[must_use]
pub fn glint_divider() -> Element {
    let side = f32::from(icons::BUTTON_SIDE);
    let mut glint = Element::new(Role::Icon)
        .width(side)
        .height(side)
        .background_image(vec![gradient::AMETHYST_GLINT])
        .color(color::AMETHYST_TEXT)
        .passes(true);
    glint.shows = Some(Shown::Icon(icons::GLINT, icons::BUTTON_SIDE));
    row()
        .height(side)
        .shrink(0.0)
        .align_items(Align::Center)
        .child(
            row()
                .grow(1.0)
                .height(size::AMETHYST_HAIRLINE)
                .background_image(vec![gradient::AMETHYST_DIVIDER])
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .passes(true)
                .child(glint),
        )
}

/// The divider sits above the first action without consuming space in the
/// wordmark's line box. Its reflection never takes focus or a pointer hit.
fn divider(inset: f32, gap: f32) -> Element {
    let side = f32::from(icons::BUTTON_SIDE);
    let mut glint = Element::new(Role::Icon)
        .width(side)
        .height(side)
        .background_image(vec![gradient::AMETHYST_GLINT])
        .color(color::AMETHYST_TEXT)
        .passes(true);
    glint.shows = Some(Shown::Icon(icons::GLINT, icons::BUTTON_SIDE));
    row()
        .position(Position::Absolute)
        .inset([None, Some(inset), Some(gap), Some(inset)])
        .height(size::AMETHYST_HAIRLINE)
        .background_image(vec![gradient::AMETHYST_DIVIDER])
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .passes(true)
        .child(glint)
}

/// Use exactly the travel of the menu slider's larger thumb.
#[must_use]
pub fn level_at(x: f32, left: f32, width: f32) -> u8 {
    super::slider::level_with_thumb(x, left, width, size::AMETHYST_THUMB)
}

/// Layout places this last child in the right gutter of the viewport.
fn scrollbar() -> Element {
    let mut thumb = row()
        .position(Position::Absolute)
        .inset([Some(0.0), Some(0.0), None, None])
        .width(size::AMETHYST_RULE)
        .height(0.0)
        .passes(true)
        .radius(size::AMETHYST_RULE / 2.0)
        .background(color::AMETHYST_SILVER)
        .child(
            controls::chevron(false)
                .name("more below")
                .position(Position::Absolute),
        );
    thumb.role = kit_frame::frame::Role::Custom("scrollbar");
    thumb
}
