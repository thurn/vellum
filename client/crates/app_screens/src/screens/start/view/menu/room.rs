//! The player's name and deck share a panel. The host can fill the first
//! open seat or add another seat. Guests can mark themselves ready.

use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Action, Align, Element, Justify, row, text};
use kit_ui::widgets::amethyst::{self, Card, form};
use kit_ui::widgets::{FieldState, MenuRow, icon_button, icons};
use vellum_messages::Msg;
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer, SeatView};
use vellum_protocol::{COMMANDER_FORMAT, DECKS, MatchLength, RANDOM_DECK};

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

/// Only the roster scrolls while the host gathers players. Start stays in the card footer.
///
/// Between the game's start and its first view (`State::dealing`), the card keeps the layout it
/// had while gathering, with its controls disabled, so nothing moves before the table appears.
/// Only a player who comes back to the page during the game is offered a return to it.
pub(super) fn view(card: Card, state: &State, input: &Inputs) -> (Element, Option<Element>) {
    let words = input.words;
    let Some(room) = &state.multiplayer.room else {
        return (card.body(), None);
    };
    let host = room.you == 0;
    let dealing = state.dealing();
    let gathering = room.state == RoomState::Gathering || dealing;
    let mut settings = (gathering && !matches!(room.format.as_str(), DANDAN | COMMANDER_FORMAT))
        .then(|| {
            let ante = if room.options.ante {
                Msg::screen_ante_on()
            } else {
                Msg::screen_ante_off()
            };
            card.form_pair(
                label(&words.format(&super::match_label(room.options.match_length))),
                label(&words.format(&ante)),
            )
        });
    let mut body = card.body().gap(space::L);
    // Guests see the settings before reaching Ready. The host's roster stays at the top.
    if !host {
        body = body.children(settings.take());
    }
    let open = room
        .seats
        .iter()
        .position(|seat| seat.player == SeatPlayer::Open);
    for (index, seat) in room.seats.iter().enumerate() {
        let at = u8::try_from(index).unwrap_or(u8::MAX);
        let panel = if at == room.you && gathering {
            let open = state.open == Some(Side::Own) && !dealing;
            own_seat(card, input, room, seat, open)
        } else {
            let player = seat_row(input, room, (at, seat), host && gathering);
            if gathering && host && Some(index) == open {
                form::group()
                    .child(player)
                    .child(invitations(card, state, input, room))
            } else {
                player.min_height(size::TARGET)
            }
        };
        body = body.child(panel.name(SEAT_NAMES.get(index).copied().unwrap_or("seat")));
    }
    body = body.children(settings);
    if gathering && host {
        let range = seat_range(room);
        if range.start() != range.end() {
            body = body.child(
                card.text_action(icons::PLUS, &words.format(&Msg::screen_add_seat()))
                    .enabled(room.seats.len() < *range.end())
                    .on_press(Message::Room(RoomMessage::AddSeat { agent: false })),
            );
        }
    }
    let mut footer = None;
    let shown = if dealing {
        &RoomState::Gathering
    } else {
        &room.state
    };
    let action = match (shown, host) {
        (RoomState::Gathering, true) => {
            let start = card
                .primary_button(&words.format(&Msg::screen_start()))
                .min_width(size::BUTTON_MIN_WIDTH)
                .min_height(size::BUTTON_HEIGHT)
                .enabled(startable(room))
                .on_press(Message::Room(RoomMessage::Start));
            footer = Some(card.footer([start]));
            None
        }
        (RoomState::Gathering, false) => {
            Some(card.compact_control(invite_button(card, state, input, room)))
        }
        (RoomState::Playing { .. }, _) => Some(
            card.primary_button(&words.format(&Msg::screen_return_to_game()))
                .min_width(size::BUTTON_MIN_WIDTH)
                .min_height(size::BUTTON_HEIGHT)
                .on_press(Message::Open(Screen::Game)),
        ),
        (RoomState::Over, true) => Some(
            card.primary_button(&words.format(&Msg::screen_play_again()))
                .min_width(size::BUTTON_MIN_WIDTH)
                .min_height(size::BUTTON_HEIGHT)
                .on_press(Message::Room(RoomMessage::PlayAgain)),
        ),
        (RoomState::Over, false) => None,
    };
    let body = body.children(action);
    if dealing {
        (disabled(body), footer.map(disabled))
    } else {
        (body, footer)
    }
}

/// `element` with every button, toggle and field in it disabled.
fn disabled(mut element: Element) -> Element {
    if element.press.is_some() || element.field.is_some() {
        element.enabled = false;
    }
    element.children = element.children.into_iter().map(disabled).collect();
    element
}

fn invite_button(card: Card, state: &State, input: &Inputs, room: &RoomView) -> Element {
    let words = input.words;
    // The invite is empty until the host's endpoint has opened, which waits for a relay, and again
    // for the host while that endpoint has lost its relay.
    let invite = match (input.column.is_some(), state.multiplayer.copied) {
        _ if room.invite.is_empty() => Msg::screen_connecting(),
        (true, _) => Msg::screen_share(),
        (false, true) => Msg::screen_copied(),
        (false, false) => Msg::screen_copy_invite(),
    };
    card.marked_button(icons::LINK, &words.format(&invite))
        .enabled(!room.invite.is_empty())
        .on_press(Message::Room(RoomMessage::Invite))
}

fn invitations(card: Card, state: &State, input: &Inputs, room: &RoomView) -> Element {
    let ai = card
        .marked_button(icons::CHIP, &input.words.format(&Msg::screen_add_ai()))
        .on_press(Message::Room(RoomMessage::AddSeat { agent: true }));
    card.form_pair(invite_button(card, state, input, room), ai)
}

/// Whether the host can start: every guest is connected and ready, as the host's room
/// requires.
fn startable(room: &RoomView) -> bool {
    room.seats.iter().all(|seat| match seat.player {
        SeatPlayer::Guest { .. } => seat.ready && seat.connected,
        SeatPlayer::Host { .. } | SeatPlayer::Open | SeatPlayer::Agent => true,
    })
}

/// Dandân and Best of 3 are for two players. Other rooms seat `SEATS`.
fn seat_range(room: &RoomView) -> std::ops::RangeInclusive<usize> {
    if room.format == DANDAN || room.options.match_length == MatchLength::BestOfThree {
        2..=2
    } else {
        usize::from(*SEATS.start())..=usize::from(*SEATS.end())
    }
}

/// The localized format name shown in the list of open games.
pub(super) fn format_title(words: &game_table::words::Words, format: &str) -> String {
    words.format(&match format {
        DANDAN => Msg::screen_dandan(),
        COMMANDER_FORMAT => Msg::screen_commander(),
        _ => Msg::screen_constructed(),
    })
}

fn own_seat(card: Card, input: &Inputs, room: &RoomView, seat: &SeatView, open: bool) -> Element {
    let words = input.words;
    let host = room.you == 0;
    let state = FieldState {
        placeholder: words.format(&Msg::screen_player_name()),
        ..input.fields.get(NAME)
    };
    let name = form::labeled(
        &words.format(&Msg::screen_room_name()),
        card.compact_control(amethyst::text_field(NAME, &state)),
    );
    let fields = if room.format == DANDAN {
        name
    } else {
        let deck = form::labeled(
            &words.format(&Msg::screen_room_deck()),
            card.compact_control(deck_picker(card, words, room, seat, open)),
        );
        card.form_pair(name, deck)
    };
    let mut panel = form::group();
    if host {
        panel = panel.child(
            row()
                .align_items(Align::Center)
                .gap(space::M)
                .child(form::mark(icons::CROWN, size::CHECK))
                .child(label(&words.format(&Msg::screen_room_host()))),
        );
    }
    panel = panel.child(fields);
    if !host {
        panel = panel.child(card.preference_toggle(
            &words.format(&Msg::screen_ready()),
            seat.ready,
            None,
            Action::new(Message::Room(RoomMessage::Ready(!seat.ready))),
        ));
    }
    panel
}

/// An open seat or another player, with a ready mark and an optional remove action.
fn seat_row(input: &Inputs, room: &RoomView, (at, seat): (u8, &SeatView), host: bool) -> Element {
    let words = input.words;
    let name = match &seat.player {
        SeatPlayer::Host { name } | SeatPlayer::Guest { name } => shown_name(words, name),
        SeatPlayer::Open => words.format(&Msg::screen_open_seat()),
        SeatPlayer::Agent => words.format(&Msg::screen_ai_seat()),
    };
    let mut name = label(&name).grow(1.0).basis(0.0);
    if !seat.connected && matches!(seat.player, SeatPlayer::Guest { .. }) {
        name.style.opacity = DISCONNECTED_OPACITY;
    }
    let icon = match seat.player {
        SeatPlayer::Host { .. } => icons::CROWN,
        SeatPlayer::Agent => icons::CHIP,
        _ => icons::PERSON,
    };
    let ready = matches!(seat.player, SeatPlayer::Guest { .. }) && seat.ready;
    let tick = ready.then(|| {
        row()
            .name(&words.format(&Msg::screen_ready()))
            .width(size::CHECK)
            .height(size::CHECK)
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
    row()
        .shrink(0.0)
        .align_items(Align::Center)
        .gap(space::M)
        .child(form::mark(icon, size::CHECK))
        .child(name)
        .children(tick)
        .children(remove)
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
    card.dropdown(
        &legend,
        &chosen,
        open.then_some(rows.as_slice()),
        Action::new(Message::Dropdown(Side::Own)),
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
        .style(type_style::CAPTION)
        .color(color::TEXT)
        .min_width(0.0)
}
