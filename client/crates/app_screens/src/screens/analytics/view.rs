//! The Analytics prompt as the flat layer draws it: the Amethyst card with the title, the
//! question and the two answers, over the whole window. Arena asks nothing like it (UI
//! Conventions, "Not seen in Arena").

use super::{Inputs, Message};
use kit_ui::element::Element;
use vellum_messages::Msg;

/// The card that takes every press meant for what is under it, in a game and on the main menu.
pub(super) fn analytics(input: &Inputs) -> Element {
    let card = kit_ui::widgets::amethyst::Card::fit(input.window, input.compact);
    let words = &input.words;
    card.short_question(
        &words.format(&Msg::screen_analytics_title()),
        &words.format(&Msg::screen_analytics_body()),
        // Sure is on the left, where `question` puts the first answer.
        card.primary_button(&words.format(&Msg::screen_analytics_yes()))
            .on_press(Message::Answer(true)),
        card.button(&words.format(&Msg::screen_analytics_no()))
            .on_press(Message::Answer(false)),
    )
    .name("analytics")
    .modal()
    .holds_focus()
}
