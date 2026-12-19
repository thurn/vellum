//! The room's card, which the host and each guest see before the game: one row per seat with
//! its player, deck, ready mark and connected mark. The host gets Copy invite link (Share on a
//! phone), the AI switch of each open seat, Remove for each guest, and Start, or Play again
//! after the game. A guest gets its deck dropdown and Ready; it leaves with the card's close
//! button.

use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Action, Align, Element, column, row, text};
use kit_ui::widgets::MenuRow;
use kit_ui::widgets::amethyst::{Card, preferences};
use vellum_messages::Msg;
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer, SeatView};
use vellum_protocol::{COMMANDER_FORMAT, DECKS};

use super::super::{DeckPick, Inputs, Message, Side, State};
use crate::screens::Screen;
use crate::screens::start::RoomMessage;

/// `RoomView::format` of a Dandân game, whose players share one deck and pick none.
const DANDAN: &str = "dandan";

/// The names of the seats' rows, which tests and the interface checks find them by: one for
/// each of the table's six seats, since siblings may not share a name.
const SEAT_NAMES: [&str; 6] = ["seat 1", "seat 2", "seat 3", "seat 4", "seat 5", "seat 6"];

/// The room's card body, or a line saying no room is open.
pub(super) fn view(card: Card, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let Some(room) = &state.multiplayer.room else {
        return card.body();
    };
    let host = room.you == 0;
    let mut body = card
        .body()
        .gap(0.0)
        .child(caption(&format_title(words, room)));
    for (at, seat) in room.seats.iter().enumerate() {
        let at = u8::try_from(at).unwrap_or(u8::MAX);
        body = body
            .child(seat_row(card, words, room, (at, seat), host))
            .child(preferences::rule());
    }
    if !host
        && room.state == RoomState::Gathering
        && let Some(you) = room.seats.get(usize::from(room.you))
    {
        if room.format != DANDAN {
            body = body
                .child(deck_picker(
                    card,
                    words,
                    room,
                    you,
                    state.open == Some(Side::Own),
                ))
                .child(preferences::rule());
        }
        body = body.child(card.preference_toggle(
            &words.format(&Msg::screen_ready()),
            you.ready,
            None,
            Action::new(Message::Room(RoomMessage::Ready(!you.ready))),
        ));
    }
    body = body.child(row().grow(1.0).min_height(space::L));
    // The invite is empty until the host's endpoint has opened, which waits for a relay.
    let invite = if room.invite.is_empty() {
        Msg::screen_connecting()
    } else if input.column.is_some() {
        Msg::screen_share()
    } else {
        Msg::screen_copy_invite()
    };
    let foot: Vec<Element> = match (&room.state, host) {
        (RoomState::Gathering, true) => vec![
            card.button(&words.format(&invite))
                .enabled(!room.invite.is_empty())
                .on_press(Message::Room(RoomMessage::Invite))
                .margin([0.0, 0.0, space::M, 0.0]),
            card.action(&words.format(&Msg::screen_start()))
                .enabled(startable(room))
                .on_press(Message::Room(RoomMessage::Start)),
        ],
        (RoomState::Gathering, false) => vec![
            card.button(&words.format(&invite))
                .enabled(!room.invite.is_empty())
                .on_press(Message::Room(RoomMessage::Invite)),
        ],
        (RoomState::Playing { .. }, _) => vec![
            card.action(&words.format(&Msg::screen_return_to_game()))
                .on_press(Message::Open(Screen::Game)),
        ],
        (RoomState::Over, true) => vec![
            card.action(&words.format(&Msg::screen_play_again()))
                .on_press(Message::Room(RoomMessage::PlayAgain)),
        ],
        (RoomState::Over, false) => Vec::new(),
    };
    body.children(foot)
}

/// Whether the host can start: every guest is connected and ready, as the host's room
/// requires.
fn startable(room: &RoomView) -> bool {
    room.seats.iter().all(|seat| match seat.player {
        SeatPlayer::Guest { .. } => seat.ready && seat.connected,
        SeatPlayer::Host { .. } | SeatPlayer::Open | SeatPlayer::Agent => true,
    })
}

/// The room's format and seat count over its seats, as "Commander · 4 seats".
fn format_title(words: &game_table::words::Words, room: &RoomView) -> String {
    let format = words.format(&match room.format.as_str() {
        DANDAN => Msg::screen_dandan(),
        COMMANDER_FORMAT => Msg::screen_commander(),
        _ => Msg::screen_constructed(),
    });
    let seats = u8::try_from(room.seats.len()).unwrap_or(u8::MAX);
    words.format(&Msg::screen_room_format(format.as_str(), seats.to_string()))
}

/// One seat: its player's name and marks on the first line, its deck and the host's control
/// for it on the second.
fn seat_row(
    card: Card,
    words: &game_table::words::Words,
    room: &RoomView,
    (at, seat): (u8, &SeatView),
    host: bool,
) -> Element {
    let name = match &seat.player {
        SeatPlayer::Host { name } | SeatPlayer::Guest { name } => shown_name(words, name),
        SeatPlayer::Open => words.format(&Msg::screen_open_seat()),
        SeatPlayer::Agent => words.format(&Msg::screen_ai_seat()),
    };
    let name = if at == room.you {
        words.format(&Msg::screen_seat_you(name.as_str()))
    } else {
        name
    };
    let mark = match &seat.player {
        _ if !seat.connected => Some((Msg::screen_disconnected(), color::STAT_DOWN)),
        SeatPlayer::Guest { .. } if seat.ready => {
            Some((Msg::screen_ready(), color::AMETHYST_HEADING))
        }
        SeatPlayer::Guest { .. } => Some((Msg::screen_not_ready(), color::AMETHYST_SILVER)),
        SeatPlayer::Host { .. } | SeatPlayer::Open | SeatPlayer::Agent => None,
    };
    let first = row()
        .align_items(Align::Center)
        .gap(space::M)
        .child(label(&name).grow(1.0).basis(0.0))
        .children(mark.map(|(mark, tint)| {
            text(&words.format(&mark))
                .style(type_style::AMETHYST_HELP)
                .color(tint)
                .shrink(0.0)
        }));
    let deck = match (&seat.player, &seat.deck) {
        (SeatPlayer::Open | SeatPlayer::Agent, _) => None,
        _ if room.format == DANDAN => None,
        (_, Some(key)) => Some(deck_title(words, key)),
        (_, None) => Some(words.format(&Msg::screen_no_deck())),
    };
    let gathering = room.state == RoomState::Gathering;
    let control = match &seat.player {
        _ if !host || !gathering => None,
        SeatPlayer::Open => Some((
            Msg::screen_add_ai(),
            RoomMessage::SeatAgent {
                seat: at,
                agent: true,
            },
        )),
        SeatPlayer::Agent => Some((
            Msg::screen_remove_ai(),
            RoomMessage::SeatAgent {
                seat: at,
                agent: false,
            },
        )),
        SeatPlayer::Guest { .. } => Some((Msg::screen_remove(), RoomMessage::Remove(at))),
        SeatPlayer::Host { .. } => None,
    };
    let second = (deck.is_some() || control.is_some()).then(|| {
        row()
            .align_items(Align::Center)
            .gap(space::M)
            .child(
                text(deck.as_deref().unwrap_or_default())
                    .style(type_style::AMETHYST_HELP)
                    .color(color::AMETHYST_TEXT)
                    .min_width(0.0)
                    .grow(1.0)
                    .basis(0.0),
            )
            .children(control.map(|(words_of, press)| {
                card.button(&words.format(&words_of))
                    .shrink(0.0)
                    .on_press(Message::Room(press))
            }))
    });
    let mut seat = column()
        .name(SEAT_NAMES.get(usize::from(at)).copied().unwrap_or("seat"))
        .shrink(0.0)
        .gap(space::S)
        .min_height(size::AMETHYST_TARGET)
        .child(first)
        .children(second);
    seat.style.padding = [space::S, 0.0, space::S, 0.0];
    seat
}

/// The guest's deck dropdown: the decks of the room's format, none chosen until it picks one.
fn deck_picker(
    card: Card,
    words: &game_table::words::Words,
    room: &RoomView,
    you: &SeatView,
    open: bool,
) -> Element {
    let commander = room.format == COMMANDER_FORMAT;
    let rows: Vec<MenuRow> = (DECKS.iter().enumerate())
        .filter(|(_, deck)| !deck.shared && (deck.format == Some(COMMANDER_FORMAT)) == commander)
        .map(|(at, deck)| {
            let mut row = MenuRow::new(deck.title);
            row.checked = you.deck.as_deref() == Some(deck.key);
            row.action = Some(Action::new(Message::Room(RoomMessage::Deck(DeckPick::At(
                at,
            )))));
            row
        })
        .collect();
    let chosen = you.deck.as_deref().map_or_else(
        || words.format(&Msg::screen_choose_deck()),
        |key| deck_title(words, key),
    );
    let legend = words.format(&Msg::screen_deck_legend());
    card.row(
        &legend,
        card.dropdown(
            &legend,
            &chosen,
            open.then_some(rows.as_slice()),
            Action::new(Message::Dropdown(Side::Own)),
        ),
    )
}

/// The title of the deck `key` names, or the key itself for a deck this version lacks.
fn deck_title(words: &game_table::words::Words, key: &str) -> String {
    if key == vellum_protocol::RANDOM_DECK {
        return words.format(&Msg::screen_random_deck());
    }
    DECKS
        .iter()
        .find(|deck| deck.key == key)
        .map_or_else(|| key.to_owned(), |deck| deck.title.to_owned())
}

/// A player's name as the room shows it: an empty one is "Player".
fn shown_name(words: &game_table::words::Words, name: &str) -> String {
    if name.trim().is_empty() {
        words.format(&Msg::screen_player_name())
    } else {
        name.to_owned()
    }
}

fn label(words: &str) -> Element {
    text(words)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
}

fn caption(words: &str) -> Element {
    label(words).margin([space::S, 0.0, space::S, 0.0])
}
