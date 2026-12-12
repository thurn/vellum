//! Saved decks, pasted lists and one-copy sideboard changes. The session owns
//! all counts. A move changes the list only when the next lobby view arrives.

use super::super::{DECKLIST_HEIGHT, LobbyIn, counts, say};
use super::{action, detail, line};
use crate::features::lobby::Message;
use crate::manual::lobby::{DECK_NAME, DECKLIST, DeckPanel, own, swapped};
use game_table::words::Words;
use kit_base::tokens::{size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, TextAlign, column, row};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::icons;
use vellum_messages::Msg;
use vellum_protocol::ipc::LobbyView;
use vellum_protocol::ipc::decks::SavedDeck;

type Contents = (Msg, Element, Option<Element>);

pub(super) fn description(words: &Words, name: &str, totals: Option<Msg>) -> Element {
    column()
        .gap(space::S)
        .min_width(0.0)
        .shrink(0.0)
        .child(line(name).style(type_style::AMETHYST_CAPTION))
        .children(totals.map(|msg| detail(&say(words, msg))))
}

fn saved_deck(words: &Words, saved: &SavedDeck) -> Element {
    description(
        words,
        &saved.deck.name,
        Some(counts(
            u32::from(saved.main_count),
            u32::from(saved.side_count),
        )),
    )
}

pub(super) fn unknown<'a>(words: &Words, names: impl Iterator<Item = &'a String>) -> Element {
    column()
        .gap(space::S)
        .shrink(0.0)
        .child(
            detail(&say(words, Msg::screen_lobby_unknown_cards()))
                .style(type_style::AMETHYST_CAPTION),
        )
        .children(names.map(|name| line(name)))
}

pub(super) fn library(card: Card, input: &LobbyIn, panel: DeckPanel) -> Contents {
    if panel == DeckPanel::Paste {
        return paste(card, input);
    }
    let lobby = input.lobby;
    let words = input.words;
    let title = if panel == DeckPanel::Opponent {
        Msg::screen_lobby_choose_opponent_deck()
    } else {
        Msg::screen_lobby_choose_deck()
    };
    let mut body = card.body().gap(space::L);
    if let Some(error) = &lobby.deck_error {
        body = body.child(detail(&words.format(error)));
    } else if lobby.saved.is_empty() {
        let state = if lobby.reading {
            Msg::screen_lobby_reading_decks()
        } else {
            Msg::screen_lobby_no_saved_decks()
        };
        body = body
            .child(column().grow(1.0))
            .child(
                line(&say(words, state))
                    .style(type_style::AMETHYST_CAPTION)
                    .text_align(TextAlign::Center),
            )
            .child(column().grow(1.0));
    }
    for (index, saved) in (0u16..).zip(&lobby.saved) {
        // Keep the counts inside the same hit area. A long deck name can
        // wrap to another line without reducing its type size.
        let mut choice = card
            .action(&saved.deck.name)
            .on_press(Message::Review(index));
        choice.style.height = None;
        choice.text = None;
        body = body.child(
            choice
                .fit(false)
                .min_height(size::AMETHYST_ROW)
                .padding(space::L - space::S)
                .child(saved_deck(words, saved).grow(1.0).basis(0.0).passes(true)),
        );
    }
    let paste = (panel == DeckPanel::Saved).then(|| {
        card.action(&say(words, Msg::screen_lobby_paste()))
            .on_press(Message::PasteFromList)
    });
    (title, body, paste)
}

pub(super) fn review(card: Card, input: &LobbyIn, index: u16) -> Contents {
    let words = input.words;
    let Some(saved) = input.lobby.saved.get(usize::from(index)) else {
        return (Msg::screen_lobby_deck(), card.body(), None);
    };
    let deck = &saved.deck;
    let mut body = card.body().gap(space::M).child(saved_deck(words, saved));
    if !deck.unknown.is_empty() || !deck.skipped.is_empty() {
        body = body
            .child(preferences::rule())
            .child(unknown(words, deck.unknown.iter().chain(&deck.skipped)));
    }
    for (title, cards) in [
        (Msg::screen_lobby_main_deck(), &deck.main),
        (Msg::screen_lobby_sideboard(), &deck.side),
    ] {
        if !cards.is_empty() {
            let rows = cards.iter().map(|(name, count)| {
                row()
                    .align_items(Align::Center)
                    .min_height(size::AMETHYST_TARGET)
                    .child(
                        line(&say(
                            words,
                            Msg::screen_lobby_copies(count.to_string(), name.as_str()),
                        ))
                        .style(type_style::AMETHYST_LABEL)
                        .grow(1.0)
                        .basis(0.0),
                    )
            });
            body = body.child(preferences::heading(icons::CARDS, &say(words, title), rows));
        }
    }
    let load = card
        .action(&say(words, Msg::screen_lobby_load()))
        .on_press(Message::Pick(index));
    (Msg::screen_lobby_deck(), body, Some(load))
}

pub(super) fn paste(card: Card, input: &LobbyIn) -> Contents {
    let words = input.words;
    let name = input.fields.get(DECK_NAME);
    let mut list = input.fields.get(DECKLIST);
    list.placeholder = say(words, Msg::screen_lobby_decklist_placeholder());
    let mut edit = amethyst::text_field(DECKLIST, &list).min_height(DECKLIST_HEIGHT);
    edit.multiline = true;
    let field = |label, control| {
        // Reveal the label with its field when the keyboard leaves enough room.
        let mut group = column();
        group.role = Role::Custom("setting");
        group
            .gap(space::M)
            .shrink(0.0)
            .child(line(&say(words, label)).style(type_style::AMETHYST_CAPTION))
            .child(control)
    };
    let body = card
        .body()
        .gap(space::L)
        .child(field(
            Msg::screen_lobby_deck_name(),
            amethyst::text_field(DECK_NAME, &name),
        ))
        .child(field(Msg::screen_lobby_decklist(), edit.grow(1.0)).grow(1.0));
    let import = card
        .action(&say(words, Msg::screen_lobby_import()))
        .enabled(
            !input.lobby.importing && !name.text.trim().is_empty() && !list.text.trim().is_empty(),
        )
        .on_press(Message::Import {
            name: name.text.trim().to_owned(),
            text: list.text,
        });
    (Msg::screen_lobby_paste(), body, Some(import))
}

pub(super) fn sideboard(card: Card, view: &LobbyView, words: &Words) -> Contents {
    let mut body = card.body().gap(space::M);
    if let Some(seat) = own(view) {
        body = body.child(line(&say(words, counts(seat.main_count, seat.side_count))));
    }
    for (from_side, title, cards) in [
        (false, Msg::screen_lobby_main_deck(), &view.main),
        (true, Msg::screen_lobby_sideboard(), &view.side),
    ] {
        let rows = (0u16..).zip(cards).map(|(index, (name, count))| {
            let (short, full) = if from_side {
                (
                    Msg::screen_lobby_to_main(),
                    Msg::screen_lobby_move_to_main(name.as_str()),
                )
            } else {
                (
                    Msg::screen_lobby_to_sideboard(),
                    Msg::screen_lobby_move_to_sideboard(name.as_str()),
                )
            };
            let move_one = action(card, &say(words, short))
                .height(size::AMETHYST_TARGET)
                .style(type_style::AMETHYST_VALUE)
                .name(&say(words, full))
                .on_press(Message::ChangeLobby(
                    swapped(view, from_side, index).expect("the card is in the displayed zone"),
                ));
            let copies = say(
                words,
                Msg::screen_lobby_copies(count.to_string(), name.as_str()),
            );
            card.row(&copies, move_one)
        });
        body = body.child(preferences::heading(icons::CARDS, &say(words, title), rows));
    }
    let done = card
        .action(&say(words, Msg::screen_lobby_done()))
        .on_press(Message::Back);
    (Msg::screen_lobby_sideboard_swap(), body, Some(done))
}
