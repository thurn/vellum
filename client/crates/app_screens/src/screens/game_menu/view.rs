//! The game menu's card: an Amethyst card titled Menu with one action per line, or the question
//! whether to concede, over the dimmed table.

use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Align, Element, LayerDepth, column, text};
use kit_ui::widgets::amethyst::Card;
use kit_ui::widgets::{icon_button, icons};
use vellum_messages::Msg;

use super::{Inputs, Message, State};

/// The name of the card's root, which the client's tests and the autoplay lists know it by.
pub const NAME: &str = "game menu";

pub(super) fn view(state: State, input: &Inputs) -> Element {
    let words = &input.words;
    let card = Card::fit(input.window, input.compact);
    let action = |label: Msg, press: Message| card.action(&words.format(&label)).on_press(press);
    let concede = words.format(&Msg::screen_concede());
    let shown = if state.confirm_concede {
        card.question(
            &concede,
            &words.format(&Msg::screen_concede_confirm()),
            action(Msg::screen_back(), Message::Back),
            card.action(&concede).on_press(Message::ConfirmConcede),
        )
    } else {
        let actions = [
            Some(action(Msg::screen_return_to_game(), Message::Close)),
            Some(action(Msg::screen_settings(), Message::Settings)),
            input
                .can_delegate
                .then(|| action(Msg::screen_choose_for_me(), Message::Delegate)),
            input
                .compact
                .then(|| action(Msg::screen_log(), Message::ShowLog)),
            input
                .compact
                .then(|| action(Msg::screen_report_bug(), Message::ReportBug)),
            (!input.game_over).then(|| action(Msg::screen_concede(), Message::Concede)),
        ];
        let close =
            icon_button(icons::CLOSE, &words.format(&Msg::screen_close())).on_press(Message::Close);
        let foot = input.commit.map(|commit| {
            let mut foot = column().align_items(Align::Center).child(
                text(commit)
                    .style(type_style::AMETHYST_HELP)
                    .color(color::AMETHYST_SILVER),
            );
            foot.style.padding = [space::S, space::L, space::M, space::L];
            foot
        });
        card.assemble_named(
            NAME,
            card.header(&words.format(&Msg::screen_menu()), close),
            card.body()
                .gap(space::M)
                .children(actions.into_iter().flatten()),
            foot,
        )
    };
    modal(shown)
}

/// The card dims the table, takes every press and holds the focus, as the settings sheet did,
/// and stands above raised or shown cards on the table, such as an open card browser.
fn modal(mut root: Element) -> Element {
    NAME.clone_into(&mut root.name);
    let mut root = root.background(color::BACKDROP).modal().holds_focus();
    root.layer_depth = LayerDepth::Foreground;
    root
}
