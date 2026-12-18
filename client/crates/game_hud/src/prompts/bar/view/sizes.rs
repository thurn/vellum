//! How much room the floating bar's buttons and pill need, and the buttons sized to the dock.

use kit_base::tokens::type_style;
use kit_text::text::TypeStyle;
use kit_ui::element::Element;
use vellum_protocol::prompt::PromptButton;
use vellum_protocol::protocol::Side;

use super::PromptSlots;

impl PromptSlots<'_> {
    /// Estimates how much room a button needs when finding a clear spot for it.
    pub(super) fn button_width(&self, label: &str) -> f32 {
        (self
            .metrics
            .text_width(label, self.metrics.button_text * self.font_scale)
            + 2.0 * self.metrics.button_padding)
            .max(self.metrics.button_min_width)
    }

    /// Estimates how much room `button_view` needs, by its label.
    pub(super) fn label_width(&self, button_view: &PromptButton) -> f32 {
        self.button_width(&self.words.format(&button_view.label))
    }

    /// Estimates how wide the longest word of `asks` is in the pill, which a line must hold.
    pub(super) fn word_width(&self, asks: &str) -> f32 {
        asks.split_whitespace()
            .map(|word| {
                self.metrics
                    .text_width(word, self.metrics.pill_text * self.font_scale)
            })
            .fold(0.0, f32::max)
    }

    /// Estimates how wide the pill must be to say `asks` on one line.
    pub(super) fn pill_width(&self, asks: &str) -> f32 {
        self.metrics
            .text_width(asks, self.metrics.pill_text * self.font_scale)
            + 2.0 * self.metrics.pill_padding
    }

    pub(super) fn button(&self, button_view: &PromptButton) -> Element {
        self.sized(super::super::heading::action_button(
            button_view,
            self.words,
            false,
        ))
    }

    pub(super) fn sized(&self, element: Element) -> Element {
        let mut element = element
            .height(self.dock.height)
            .min_width(self.metrics.button_min_width)
            .style(TypeStyle {
                size: self.metrics.button_text,
                ..type_style::BUTTON
            });
        let padding = self.metrics.button_padding;
        element.style.padding = [0.0, padding, 0.0, padding];
        element
    }

    /// The buttons that start the combos the open priority offers, by offer number and words.
    pub(super) fn combo_buttons(&self, combos: &[(u16, String)]) -> Vec<Element> {
        (combos.iter())
            .map(|combo| self.sized(super::super::combo::button_for(combo)))
            .collect()
    }

    /// About how large each of those buttons is.
    pub(super) fn combo_sizes<'a>(
        &'a self,
        combos: &'a [(u16, String)],
    ) -> impl Iterator<Item = (f32, f32)> + 'a {
        (combos.iter()).map(|(_, label)| (self.button_width(label), self.dock.height))
    }

    /// The buttons that open the lands' rows the open decision can take a card from, by side
    /// and words (`bar::lands`). Each is as narrow as its longest word allows, so that the stacked buttons stay about as
    /// narrow as they are without it and keep their place beside the stack: its words
    /// ("Their Lands") take two lines of two thirds of the button text, as the browser
    /// toggle's do.
    pub(super) fn lands_buttons(&self, lands: &[(Side, String)]) -> Vec<Element> {
        (lands.iter())
            .map(|lands| {
                let mut button = self
                    .sized(super::super::lands::button_for(lands))
                    .min_width(self.lands_width(&lands.1));
                button.style.text.size = self.lands_text();
                button.style.fit = false;
                button.line_clamp(2)
            })
            .collect()
    }

    /// About how large each of those buttons is.
    pub(super) fn lands_sizes(&self, lands: &[(Side, String)]) -> impl Iterator<Item = (f32, f32)> {
        (lands.iter()).map(|(_, label)| (self.lands_width(label), self.dock.height))
    }

    /// The size of a lands button's words.
    fn lands_text(&self) -> f32 {
        self.metrics.button_text * (2.0 / 3.0) // scene-literals: two lines of this size fit the button's height.
    }

    /// How wide a lands button saying `label` is: its longest word and padding, and no less
    /// than a button's least width.
    fn lands_width(&self, label: &str) -> f32 {
        let size = self.lands_text() * self.font_scale;
        let word = (label.split_whitespace())
            .map(|word| self.metrics.text_width(word, size))
            .fold(0.0, f32::max);
        (word + 2.0 * self.metrics.button_padding).max(self.metrics.button_min_width)
    }
}
