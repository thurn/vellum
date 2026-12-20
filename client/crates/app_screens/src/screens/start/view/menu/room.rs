//! The room's card, which the host and each guest see before the game: one row per seat with
//! its player's name. The player's own row holds their name in a text field. A guest's row is
//! ticked once the guest is ready, and dimmed while the guest is disconnected. The host gets an
//! X on each seat it may remove, Add seat and Add AI under the seats, Copy invite link (Share on
//! a phone) and Start, or Play again after the game. Each player picks only their own deck, and
//! a guest says it is ready; a guest leaves with the card's close button.

use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Action, Align, Element, Justify, row, text};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::{FieldState, MenuRow, icon_button, icons};
use vellum_messages::Msg;
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer, SeatView};
use vellum_protocol::{COMMANDER_FORMAT, DECKS, RANDOM_DECK};

use super::super::{DeckPick, Inputs, Message, Side, State};
use crate::screens::Screen;
use crate::screens::start::{NAME, RoomMessage, SEATS};

/// `RoomView::format` of a Dandân game, whose players share one deck and pick none.
const DANDAN: &str = "dandan";

/// The names of the seats' rows, which tests and the interface checks find them by: one for
/// each of the table's six seats, since siblings may not share a name.
const SEAT_NAMES: [&str; 6] = ["seat 1", "seat 2", "seat 3", "seat 4", "seat 5", "seat 6"];

/// How much a disconnected guest's name is dimmed, as an opacity.
const DISCONNECTED_OPACITY: f32 = 0.5;

/// The room's card body, or an empty body when no room is open.
pub(super) fn view(card: Card, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let Some(room) = &state.multiplayer.room else {
        return card.body();
    };
    let host = room.you == 0;
    let gathering = room.state == RoomState::Gathering;
    let mut body = card
        .body()
        .gap(0.0)
        .child(caption(&format_title(words, &room.format)));
    for (at, seat) in room.seats.iter().enumerate() {
        let at = u8::try_from(at).unwrap_or(u8::MAX);
        body = body
            .child(seat_row(input, room, (at, seat), host && gathering))
            .child(preferences::rule());
    }
    if host && gathering {
        body = body.child(seat_buttons(card, words, room));
    }
    if gathering && let Some(you) = room.seats.get(usize::from(room.you)) {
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
        if !host {
            body = body.child(card.preference_toggle(
                &words.format(&Msg::screen_ready()),
                you.ready,
                None,
                Action::new(Message::Room(RoomMessage::Ready(!you.ready))),
            ));
        }
    }
    body = body.child(row().grow(1.0).min_height(space::L));
    // The invite is empty until the host's endpoint has opened, which waits for a relay.
    let invite = match (input.column.is_some(), state.multiplayer.copied) {
        _ if room.invite.is_empty() => Msg::screen_connecting(),
        (true, _) => Msg::screen_share(),
        (false, true) => Msg::screen_copied(),
        (false, false) => Msg::screen_copy_invite(),
    };
    let invite = card
        .button(&words.format(&invite))
        .enabled(!room.invite.is_empty())
        .on_press(Message::Room(RoomMessage::Invite));
    let foot: Vec<Element> = match (&room.state, host) {
        (RoomState::Gathering, true) => vec![
            invite.margin([0.0, 0.0, space::M, 0.0]),
            card.primary_button(&words.format(&Msg::screen_start()))
                .enabled(startable(room))
                .on_press(Message::Room(RoomMessage::Start)),
        ],
        (RoomState::Gathering, false) => vec![invite],
        (RoomState::Playing { .. }, _) => vec![
            card.primary_button(&words.format(&Msg::screen_return_to_game()))
                .on_press(Message::Open(Screen::Game)),
        ],
        (RoomState::Over, true) => vec![
            card.primary_button(&words.format(&Msg::screen_play_again()))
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

/// The fewest and most seats a room of the format seats: Dandân is for two players, and the
/// other formats seat `SEATS`.
fn seat_range(room: &RoomView) -> std::ops::RangeInclusive<usize> {
    if room.format == DANDAN {
        2..=2
    } else {
        usize::from(*SEATS.start())..=usize::from(*SEATS.end())
    }
}

/// The room's format over its seats, as "Commander".
pub(super) fn format_title(words: &game_table::words::Words, format: &str) -> String {
    words.format(&match format {
        DANDAN => Msg::screen_dandan(),
        COMMANDER_FORMAT => Msg::screen_commander(),
        _ => Msg::screen_constructed(),
    })
}

/// One seat on one line: the player's name, a tick once a guest is ready, and the host's X
/// for a seat it may remove. The player's own name is a text field.
fn seat_row(input: &Inputs, room: &RoomView, (at, seat): (u8, &SeatView), host: bool) -> Element {
    let words = input.words;
    let own = at == room.you && room.state == RoomState::Gathering;
    let name = if own {
        let state = FieldState {
            placeholder: words.format(&Msg::screen_player_name()),
            ..input.fields.get(NAME)
        };
        amethyst::text_field(NAME, &state)
            .min_width(0.0)
            .grow(1.0)
            .basis(0.0)
    } else {
        let (name, tint) = match &seat.player {
            SeatPlayer::Host { name } | SeatPlayer::Guest { name } => {
                (shown_name(words, name), color::AMETHYST_TEXT)
            }
            SeatPlayer::Open => (
                words.format(&Msg::screen_open_seat()),
                color::AMETHYST_SILVER,
            ),
            SeatPlayer::Agent => (words.format(&Msg::screen_ai_seat()), color::AMETHYST_TEXT),
        };
        let mut name = label(&name).color(tint).grow(1.0).basis(0.0);
        if !seat.connected && matches!(seat.player, SeatPlayer::Guest { .. }) {
            name.style.opacity = DISCONNECTED_OPACITY;
        }
        name
    };
    let ready = matches!(seat.player, SeatPlayer::Guest { .. }) && seat.ready;
    let tick = ready.then(|| {
        row()
            .name(&words.format(&Msg::screen_ready()))
            .width(size::AMETHYST_CHECK)
            .height(size::AMETHYST_CHECK)
            .shrink(0.0)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(amethyst::tick_mark(true))
    });
    let removable = host
        && match seat.player {
            SeatPlayer::Host { .. } => false,
            SeatPlayer::Guest { .. } | SeatPlayer::Agent => true,
            SeatPlayer::Open => room.seats.len() > *seat_range(room).start(),
        };
    let remove = removable.then(|| {
        icon_button(icons::CLOSE, &words.format(&Msg::screen_remove_seat()))
            .on_press(Message::Room(RoomMessage::RemoveSeat(at)))
    });
    let mut seat = row()
        .name(SEAT_NAMES.get(usize::from(at)).copied().unwrap_or("seat"))
        .shrink(0.0)
        .align_items(Align::Center)
        .gap(space::M)
        .min_height(size::AMETHYST_ROW - size::AMETHYST_HAIRLINE)
        .child(name)
        .children(tick)
        .children(remove);
    seat.style.padding = [space::S, 0.0, space::S, 0.0];
    seat
}

/// The host's Add seat and Add AI, side by side under the seats. A room at its most seats can
/// still have the AI play an open seat, and Dandân's two seats are fixed, so it has no Add
/// seat.
fn seat_buttons(card: Card, words: &game_table::words::Words, room: &RoomView) -> Element {
    let range = seat_range(room);
    let roomy = room.seats.len() < *range.end();
    let open = (room.seats.iter()).any(|seat| seat.player == SeatPlayer::Open);
    let button = |words_of: &str, agent: bool| {
        card.button(words_of)
            .grow(1.0)
            .basis(0.0)
            .min_width(0.0)
            .on_press(Message::Room(RoomMessage::AddSeat { agent }))
    };
    let add_seat = (range.start() != range.end())
        .then(|| button(&words.format(&Msg::screen_add_seat()), false).enabled(roomy));
    let add_ai = button(&words.format(&Msg::screen_add_ai()), true).enabled(roomy || open);
    row()
        .shrink(0.0)
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .children(add_seat)
        .child(add_ai)
}

/// The player's own deck dropdown: the decks of the room's format, and a random one outside
/// Commander. A guest has none chosen until it picks one.
fn deck_picker(
    card: Card,
    words: &game_table::words::Words,
    room: &RoomView,
    you: &SeatView,
    open: bool,
) -> Element {
    let commander = room.format == COMMANDER_FORMAT;
    let random = (!commander).then(|| {
        let mut row = MenuRow::new(&words.format(&Msg::screen_random_deck()));
        row.checked = you.deck.as_deref() == Some(RANDOM_DECK);
        row.action = Some(Action::new(Message::Room(RoomMessage::Deck(
            DeckPick::Random,
        ))));
        row
    });
    let rows: Vec<MenuRow> = random
        .into_iter()
        .chain(
            (DECKS.iter().enumerate())
                .filter(|(_, deck)| {
                    !deck.shared && (deck.format == Some(COMMANDER_FORMAT)) == commander
                })
                .map(|(at, deck)| {
                    let mut row = MenuRow::new(deck.title);
                    row.checked = you.deck.as_deref() == Some(deck.key);
                    row.action = Some(Action::new(Message::Room(RoomMessage::Deck(DeckPick::At(
                        at,
                    )))));
                    row
                }),
        )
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
    if key == RANDOM_DECK {
        return words.format(&Msg::screen_random_deck());
    }
    DECKS
        .iter()
        .find(|deck| deck.key == key)
        .map_or_else(|| key.to_owned(), |deck| deck.title.to_owned())
}

/// A player's name as the room shows it: an empty one is "Player".
pub(super) fn shown_name(words: &game_table::words::Words, name: &str) -> String {
    if name.trim().is_empty() {
        words.format(&Msg::screen_player_name())
    } else {
        name.to_owned()
    }
}

pub(super) fn label(words: &str) -> Element {
    text(words)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
}

fn caption(words: &str) -> Element {
    label(words).margin([space::S, 0.0, space::S, 0.0])
}
