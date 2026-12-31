//! The player's name and deck share a panel. The host can fill the first
//! open seat or add another seat. Guests can mark themselves ready.

use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Action, Align, Element, Justify, column, row, text};
use kit_ui::widgets::amethyst::{self, Card, form};
use kit_ui::widgets::{FieldState, MenuRow, icon_button, icons};
use vellum_messages::Msg;
use vellum_protocol::MatchLength;
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer, SeatView};

use super::super::{FormatPick, Inputs, Message, Setup, Side, State};
use crate::screens::Screen;
use crate::screens::start::room::mode;
use crate::screens::start::{NAME, RoomMessage};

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
    let Some(mode) = mode(room, input.menu) else {
        return (card.body(), None);
    };
    let host = room.you == 0;
    let dealing = state.dealing();
    let gathering = room.state == RoomState::Gathering || dealing;
    let mut settings = (gathering && mode.constructed()).then(|| {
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
            own_seat(card, state, input, mode, seat, open)
        } else {
            let player = seat_row(input, room, (at, seat), host && gathering, mode.min_seats);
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
    if gathering
        && host
        && mode.max_seats > mode.min_seats
        && room.options.match_length != MatchLength::BestOfThree
    {
        body = body.child(
            card.text_action(icons::PLUS, &words.format(&Msg::screen_add_seat()))
                .enabled(room.seats.len() < usize::from(mode.max_seats))
                .on_press(Message::Room(RoomMessage::AddSeat { agent: false })),
        );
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

fn own_seat(
    card: Card,
    state: &State,
    input: &Inputs,
    mode: FormatPick,
    seat: &SeatView,
    open: bool,
) -> Element {
    let words = input.words;
    let host = matches!(seat.player, SeatPlayer::Host { .. });
    let field = FieldState {
        placeholder: words.format(&Msg::screen_player_name()),
        ..input.fields.get(NAME)
    };
    let name = form::labeled(
        &words.format(&Msg::screen_room_name()),
        card.compact_control(amethyst::text_field(NAME, &field)),
    );
    let fields = if mode.setup == Setup::Shared {
        name
    } else {
        let deck = form::labeled(
            &words.format(&Msg::screen_room_deck()),
            card.compact_control(deck_picker(card, words, mode, seat, open)),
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
    panel = panel
        .child(fields)
        .children(super::supplement::opener(card, state, input, true));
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
fn seat_row(
    input: &Inputs,
    room: &RoomView,
    (at, seat): (u8, &SeatView),
    host: bool,
    min_seats: u8,
) -> Element {
    let words = input.words;
    let name = match &seat.player {
        SeatPlayer::Host { name } | SeatPlayer::Guest { name } => shown_name(words, name),
        SeatPlayer::Open => words.format(&Msg::screen_open_seat()),
        SeatPlayer::Agent => words.format(&Msg::screen_ai_seat()),
    };
    let mut name = label(&name);
    if !seat.connected && matches!(seat.player, SeatPlayer::Guest { .. }) {
        name.style.opacity = DISCONNECTED_OPACITY;
    }
    // Everyone sees how many cards another player brings beside their deck, and not which.
    let (attractions, sheets) = (u32::from(seat.attractions), u32::from(seat.sticker_sheets));
    if attractions + sheets > 0 {
        let brought = super::supplement::counts(input, attractions, sheets);
        name = column()
            .min_width(0.0)
            .child(name)
            .child(label(&brought).color(color::TEXT_DIM));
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
            SeatPlayer::Open => room.seats.len() > usize::from(min_seats),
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
        .child(name.grow(1.0).basis(0.0))
        .children(tick)
        .children(remove)
}

/// Guests have no deck selected until they pick one.
fn deck_picker(
    card: Card,
    words: &game_table::words::Words,
    mode: FormatPick,
    you: &SeatView,
    open: bool,
) -> Element {
    let rows: Vec<MenuRow> = mode
        .picks()
        .map(|pick| {
            let mut row = MenuRow::new(&pick.title(words));
            row.checked = you.deck.as_deref() == Some(pick.key());
            row.action = Some(Action::new(Message::Room(RoomMessage::Deck(mode, pick))));
            row
        })
        .collect();
    let chosen = you.deck.as_deref().map_or_else(
        || words.format(&Msg::screen_choose_deck()),
        |key| {
            mode.pick(key)
                .map_or_else(|| key.to_owned(), |pick| pick.title(words))
        },
    );
    let legend = words.format(&Msg::screen_deck_legend());
    card.dropdown(
        &legend,
        &chosen,
        open.then_some(rows.as_slice()),
        Action::new(Message::Dropdown(Side::Own)),
    )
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
