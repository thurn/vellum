//! The safe answer comes first in reading order. Long questions scroll
//! independently so both answers stay available at large text sizes.

use super::Card;
use crate::element::{Align, Element, TextAlign, column, holder, text};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, size, space, type_style};

/// The name of the box reserving space for the turning spinner on [`Card::progress`].
pub const PROGRESS_SPINNER: &str = "progress spinner";
/// The side in logical points of the space reserved for the spinner on [`Card::progress`],
/// matching the spinner artwork's native size so it draws without scaling.
pub const PROGRESS_SPINNER_SIZE: f32 = size::THINKING;

impl Card {
    #[must_use]
    pub fn question(self, title: &str, detail: &str, safe: Element, accept: Element) -> Element {
        self.assemble(
            self.masthead(title, None, None),
            self.body()
                .child(column().grow(1.0))
                .child(
                    text(detail)
                        .style(type_style::CAPTION)
                        .text_align(TextAlign::Center)
                        .color(color::TEXT)
                        .shrink(0.0),
                )
                .child(column().grow(1.0)),
            Some(self.footer([safe, accept])),
        )
    }

    /// A question whose card is only as tall as its title, text and answers need, up to the
    /// height of a full card, so a short question is not left in a mostly empty panel.
    #[must_use]
    pub fn short_question(
        self,
        title: &str,
        detail: &str,
        safe: Element,
        accept: Element,
    ) -> Element {
        fn shrink_panel(node: &mut Element, most: f32) -> bool {
            if node.style.surface == Some(MenuSurface::Panel) {
                node.style.height = None;
                node.style.max_height = Some(most);
                if let Some(body) = node
                    .children
                    .iter_mut()
                    .find(|child| child.name == super::BODY)
                {
                    // The body takes the height of its text instead of the room left over.
                    body.style.grow = 0.0;
                    body.style.basis = None;
                }
                return true;
            }
            node.children
                .iter_mut()
                .any(|child| shrink_panel(child, most))
        }
        let mut root = self.question(title, detail, safe, accept);
        shrink_panel(&mut root, self.height);
        root
    }

    /// Once the session accepts a request there is no second action to take.
    #[must_use]
    pub fn progress(self, title: &str, status: &str) -> Element {
        let spinner_slot = holder()
            .name(PROGRESS_SPINNER)
            .width(PROGRESS_SPINNER_SIZE)
            .height(PROGRESS_SPINNER_SIZE)
            .shrink(0.0)
            .passes(true);
        self.assemble(
            self.masthead(title, None, None),
            self.body()
                .child(column().grow(1.0))
                .child(
                    column()
                        .align_items(Align::Center)
                        .gap(space::L)
                        .shrink(0.0)
                        .child(spinner_slot)
                        .child(self.action(status).enabled(false)),
                )
                .child(column().grow(1.0)),
            None,
        )
    }
}
