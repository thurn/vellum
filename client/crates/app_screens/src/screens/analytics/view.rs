//! Consent is the last menu question before the opening hand appears.

use super::{Inputs, Message};
use kit_ui::element::Element;
use kit_ui::widgets::amethyst::Card;
use vellum_messages::Msg;

pub(super) fn analytics(input: &Inputs) -> Element {
    let card = Card::fit(input.window, input.compact);
    let words = &input.words;
    card.question(
        &words.format(&Msg::screen_analytics_title()),
        &words.format(&Msg::screen_analytics_body()),
        card.action(&words.format(&Msg::screen_no()))
            .on_press(Message::Answer(false)),
        card.action(&words.format(&Msg::screen_yes()))
            .on_press(Message::Answer(true)),
    )
    .name("analytics")
    .modal()
    .holds_focus()
}
