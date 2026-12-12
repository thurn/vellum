//! Only the session can change a seat, start a game or accept new settings.
//! The card presents the latest snapshot and keeps edits local until Save.

mod decks;

use super::{LobbyIn, Message, Page, counts, say, settings, summary};
use crate::manual::lobby::{
    ASSISTS, STARTING_HAND_SIZE, STARTING_LIFE, asked_settings, assist_label, hosting, own,
    toggled, unreadable,
};
use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Action, Align, Element, TextAlign, column, row, text};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::icons;
use vellum_messages::Msg;
use vellum_protocol::ipc::LobbyView;

fn line(value: &str) -> Element {
    text(value)
        .style(type_style::AMETHYST_VALUE)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
        .shrink(0.0)
}

fn detail(value: &str) -> Element {
    line(value)
        .style(type_style::AMETHYST_HELP)
        .color(color::AMETHYST_HEADING)
}

/// Keep the largest face for the action at the foot of the card.
fn action(card: Card, name: &str) -> Element {
    card.action(name)
        .height(size::AMETHYST_TARGET + space::M)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .style(type_style::AMETHYST_CAPTION)
}

fn actions(card: Card, buttons: impl IntoIterator<Item = Element>) -> Element {
    if card.width < 2.0 * size::SLIDER_WIDTH {
        return column().gap(space::M).shrink(0.0).children(buttons);
    }
    row().gap(space::M).shrink(0.0).children(
        buttons
            .into_iter()
            .map(|button| button.grow(1.0).basis(0.0)),
    )
}

pub(super) fn render(input: &LobbyIn) -> Element {
    let words = input.words;
    let label = |msg: Msg| say(words, msg);
    let card = Card::fit(input.window, input.column.is_some());
    let lobby = input.lobby;
    let overview = lobby.page == Page::Overview;
    let close = if overview {
        amethyst::icon(icons::CLOSE, &label(Msg::screen_lobby_leave()))
            .on_press(Message::ConfirmLeave)
    } else {
        amethyst::icon(icons::CLOSE, &label(Msg::screen_close())).on_press(Message::Back)
    };
    let mut body = card.body().gap(space::L);
    let mut footer = None;
    let mut title = Msg::screen_lobby_table();
    if lobby.page == Page::ConfirmLeave {
        body = body
            .child(column().grow(1.0))
            .child(
                line(&label(Msg::screen_lobby_confirm_leave()))
                    .style(type_style::AMETHYST_ACTION)
                    .text_align(TextAlign::Center)
                    .margin([0.0, 0.0, space::L, 0.0]),
            )
            .child(
                card.action(&label(Msg::table_entry_cancel()))
                    .on_press(Message::Back),
            )
            .child(action(card, &label(Msg::screen_lobby_leave())).on_press(Message::Leave))
            .child(column().grow(1.0));
    } else if let Some(view) = input.view {
        match lobby.shown() {
            Page::Overview => {
                body = overview_body(card, input, view);
                footer = Some(super::start(view, words, |name| card.action(name)));
            }
            Page::Assists => {
                title = Msg::screen_lobby_assists();
                body = body.gap(0.0);
                for assist in ASSISTS {
                    if !body.children.is_empty() {
                        body = body.child(preferences::rule());
                    }
                    let name = label(assist_label(assist));
                    body = body.child(card.preference_toggle(
                        &name,
                        view.assists.contains(&assist),
                        None,
                        Action::new(Message::ChangeLobby(toggled(view, assist))),
                    ));
                }
            }
            Page::Game => {
                title = Msg::screen_lobby_game();
                (body, footer) = game(card, input, view);
            }
            Page::Deck(panel) => (title, body, footer) = decks::library(card, input, panel),
            Page::Review(_, index) => (title, body, footer) = decks::review(card, input, index),
            Page::PasteFromList => (title, body, footer) = decks::paste(card, input),
            Page::Sideboard => (title, body, footer) = decks::sideboard(card, view, words),
            Page::ImportError => {
                title = Msg::screen_lobby_import();
                if let Some(error) = &lobby.deck_error {
                    body = body.child(detail(&words.format(error)));
                }
                footer = Some(
                    card.action(&label(Msg::screen_back()))
                        .on_press(Message::Back),
                );
            }
            Page::ConfirmLeave => unreachable!(),
        }
    }
    if let Some(error) = &lobby.link_error {
        body = body.child(detail(error));
    }
    if let Some(error) = &lobby.error {
        body = body.child(detail(&words.format(error)));
    }
    card.assemble_named(
        "lobby",
        card.header(&label(title), close),
        body,
        footer.map(|button| card.footer([button])),
    )
}

fn match_summary(card: Card, input: &LobbyIn, view: &LobbyView) -> Element {
    let words = input.words;
    let label = |msg: Msg| say(words, msg);
    let mut seats = column().gap(space::M);
    if let Some(invite) = &view.invite {
        let code = line(&label(Msg::screen_lobby_invite_code(invite.as_str())))
            .style(type_style::AMETHYST_HELP)
            .ellipsis();
        let copy = action(card, &label(Msg::screen_lobby_copy()))
            .height(size::AMETHYST_TARGET)
            .on_press(Message::CopyInvite);
        let invitation = if card.stacked() {
            column().gap(space::M).child(code).child(copy)
        } else {
            row()
                .align_items(Align::Center)
                .gap(space::M)
                .child(code.grow(1.0).basis(0.0))
                .child(copy.min_width(size::AMETHYST_TARGET).padding(space::M))
        };
        seats = seats.child(invitation);
    }
    for msg in summary::seats(view, words) {
        seats = seats.child(line(&label(msg)));
    }
    let status = if view.seats.get(1).is_some_and(|seat| seat.name.is_none()) {
        Msg::screen_lobby_waiting_for_guest()
    } else {
        summary::score(view)
    };
    let mut result = column()
        .gap(space::S)
        .child(detail(&label(status)).style(type_style::AMETHYST_CAPTION));
    if let Some(msg) = summary::result(view, words) {
        result = result.child(line(&label(msg)).style(type_style::AMETHYST_HELP));
    }
    seats = seats.child(result);
    if view.ai && hosting(view) {
        seats = seats.child(
            action(card, &label(Msg::screen_lobby_choose_opponent()))
                .on_press(Message::ChooseOpponent),
        );
    }
    preferences::heading(icons::GLOBE, &label(Msg::screen_lobby_match()), [seats])
}

fn overview_body(card: Card, input: &LobbyIn, view: &LobbyView) -> Element {
    let words = input.words;
    let label = |msg: Msg| say(words, msg);
    let button = |msg, press| action(card, &label(msg)).on_press(press);
    let mut body = card.body().gap(space::L);
    // The first heading already supplies space above its icon.
    body.style.padding[0] = 0.0;
    let multiplayer = view.seats.len() > 1 || view.invite.is_some();
    if multiplayer {
        body = body.child(match_summary(card, input, view));
    }
    let loaded = own(view).filter(|seat| seat.loaded);
    let name = match (&input.lobby.deck_name, loaded) {
        (_, None) => label(Msg::screen_lobby_no_deck()),
        (Some(name), _) => name.clone(),
        _ => label(Msg::screen_lobby_deck_loaded()),
    };
    let status = decks::description(
        words,
        &name,
        loaded.map(|seat| counts(seat.main_count, seat.side_count)),
    );
    let edit = [
        button(Msg::screen_lobby_change(), Message::Change),
        button(Msg::screen_lobby_sideboard(), Message::Sideboard).enabled(loaded.is_some()),
    ];
    let unload = loaded.map(|_| button(Msg::screen_lobby_unload(), Message::Unload));
    let mut deck = column().gap(space::M).child(status);
    // Keep the match summary and both rows of controls visible together on desktop.
    deck = if multiplayer && !card.stacked() {
        deck.child(actions(card, edit.into_iter().chain(unload)))
    } else {
        deck.child(actions(card, edit)).children(unload)
    };
    if !view.unknown.is_empty() {
        deck = deck.child(decks::unknown(words, view.unknown.iter()));
    }
    let options = [
        button(Msg::screen_lobby_assists(), Message::Assists),
        button(Msg::screen_lobby_game(), Message::Game),
    ];
    let options = if multiplayer || card.stacked() {
        actions(card, options)
    } else {
        column().gap(space::L).shrink(0.0).children(options)
    };
    body.child(preferences::heading(
        icons::CARDS,
        &label(Msg::screen_lobby_deck()),
        [deck],
    ))
    .child(preferences::rule())
    .child(options)
}

fn game(card: Card, input: &LobbyIn, view: &LobbyView) -> (Element, Option<Element>) {
    let current = view.settings;
    let label = |msg: Msg| say(input.words, msg);
    let mut body = card.body().gap(space::M);
    let mut save = None;
    let life_label = label(Msg::screen_lobby_starting_life());
    let hand_label = label(Msg::screen_lobby_starting_hand_size());
    if hosting(view) {
        let mut life = input.fields.get(STARTING_LIFE);
        let mut hand = input.fields.get(STARTING_HAND_SIZE);
        life.placeholder = current.starting_life.to_string();
        hand.placeholder = current.starting_hand_size.to_string();
        let change = asked_settings(current, &life.text, &hand.text)
            .ok()
            .flatten();
        let number = |id, state: &_, invalid| {
            let control = amethyst::text_field(id, state);
            if invalid {
                control
                    .color(color::EMBER)
                    .border((color::EMBER, size::FIELD_BORDER))
            } else {
                control
            }
        };
        body = body
            .child(card.row(
                &life_label,
                number(STARTING_LIFE, &life, unreadable::<i32>(&life.text)),
            ))
            .child(preferences::rule())
            .child(card.row(
                &hand_label,
                number(STARTING_HAND_SIZE, &hand, unreadable::<u16>(&hand.text)),
            ));
        save = Some(
            card.action(&label(Msg::screen_lobby_save_settings()))
                .enabled(change.is_some())
                .on_press(Message::SaveSettings(change)),
        );
    } else {
        body = body
            .child(card.row(&life_label, line(&current.starting_life.to_string())))
            .child(preferences::rule())
            .child(card.row(&hand_label, line(&current.starting_hand_size.to_string())));
    }
    body = body.child(preferences::rule()).child(card.row(
        &label(Msg::screen_lobby_first()),
        line(&settings::first_name(view, input.words)),
    ));
    (body, save)
}
