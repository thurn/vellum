//! The main menu and the Single Player form share the same page frame.

mod menu;

use vellum_messages::Msg;
use vellum_protocol::SessionId;
use vellum_protocol::{COMMANDER_FORMAT, DECKS};

use super::super::settings::Message as SettingsMessage;
use super::{DeckPick, FormatPick, Inputs, Message, OPPONENTS, Screen, Side, State, effort_label};
use game_table::words::Words;
use kit_ui::element::{Action, Align, Element, column};
use kit_ui::widgets::amethyst::{Card, preferences};
use kit_ui::widgets::{MenuRow, button, primary};

/// What the start screen shows: the card of the menu's current page.
#[must_use]
pub(super) fn start(state: &State, input: &Inputs) -> Element {
    menu::view(input.page, state, input)
}

/// What the screen's fields and choices allow, which both layouts read the same way.
struct Chosen {
    /// Whether an engine game goes on, which a new game concedes first.
    going_on: bool,
    /// Whether the start button can be pressed: the host has offered an opponent.
    startable: bool,
}

impl Chosen {
    fn of(state: &State, input: &Inputs) -> Self {
        Self {
            going_on: input.in_progress,
            startable: state.agent.is_some(),
        }
    }
}

/// The start button and, with a game `going_on`, the button back to it. The start button's
/// words say what it will do: start, ask to confirm a new game, or once `confirming`, concede
/// and start. Going back to a game in progress is the primary button then. While a fair deal
/// is judged (`State::dealing`), the start button is disabled and says so, and nothing goes back.
fn start_buttons(
    words: &Words,
    going_on: bool,
    state: &State,
    startable: bool,
    session: Option<SessionId>,
) -> (Element, Option<Element>) {
    if state.dealing() {
        return (
            primary(&words.format(&Msg::screen_dealing())).enabled(false),
            None,
        );
    }
    let label = words.format(&if !going_on {
        Msg::screen_start()
    } else if state.confirming.is_some() && state.confirming == session {
        Msg::screen_concede_and_start()
    } else {
        Msg::screen_new_game()
    });
    let start = if going_on {
        button(&label)
    } else {
        primary(&label)
    };
    let back = going_on.then(|| {
        primary(&words.format(&Msg::screen_return_to_game())).on_press(Message::Open(Screen::Game))
    });
    (
        start.enabled(startable).on_press(Message::Start(session)),
        back,
    )
}

/// What the dropdowns call `pick`.
fn deck_title(words: &Words, pick: DeckPick) -> String {
    pick.deck().map_or_else(
        || words.format(&Msg::screen_random_deck()),
        |deck| deck.title.to_owned(),
    )
}

/// The deck dropdowns: the player's and the opponent's for a constructed game, the player's alone
/// for Commander, and none for Dandân, whose players share one deck.
fn deck_pickers(words: &Words, state: &State, card: Card) -> Element {
    let decks = column()
        .name("decks")
        .align_self(Align::Stretch)
        .shrink(0.0)
        .min_width(0.0);
    // A Commander deck plays only its own format, against the other decks of it, which the
    // session picks, and the shared deck is the Dandân format, so the constructed lists leave
    // both out.
    let constructed: Vec<DeckPick> = std::iter::once(DeckPick::Random)
        .chain(
            (DECKS.iter().enumerate())
                .filter(|(_, deck)| deck.format.is_none() && !deck.shared)
                .map(|(at, _)| DeckPick::At(at)),
        )
        .collect();
    if state.format == FormatPick::Dandan {
        return decks;
    }
    if state.commander_game() {
        let commanders: Vec<DeckPick> = (DECKS.iter().enumerate())
            .filter(|(_, deck)| deck.format == Some(COMMANDER_FORMAT))
            .map(|(at, _)| DeckPick::At(at))
            .collect();
        return decks.child(deck_picker(
            words,
            (Side::Own, &words.format(&Msg::screen_deck_legend())),
            (state.commander, &commanders, Message::Deck),
            state.open == Some(Side::Own),
            card,
        ));
    }
    let picker =
        |side, legend: Msg, chosen, offered: &[DeckPick], press: fn(DeckPick) -> Message| {
            deck_picker(
                words,
                (side, &words.format(&legend)),
                (chosen, offered, press),
                state.open == Some(side),
                card,
            )
        };
    let theirs = picker(
        Side::Opponent,
        Msg::screen_opponent_deck_legend(),
        state.opponent_deck,
        &constructed,
        Message::OpponentDeck,
    );
    decks
        .child(picker(
            Side::Own,
            Msg::screen_deck_legend(),
            state.deck,
            &constructed,
            Message::Deck,
        ))
        .child(preferences::rule())
        .child(theirs)
}

/// The host's own deck dropdown for the format of the room being set up, or none for Dandân,
/// whose players share one deck.
fn host_deck(words: &Words, state: &State, card: Card) -> Option<Element> {
    let (chosen, offered, press): (DeckPick, Vec<DeckPick>, fn(DeckPick) -> Message) =
        match state.multiplayer.format {
            FormatPick::Dandan => return None,
            FormatPick::Commander => (
                state.commander,
                (DECKS.iter().enumerate())
                    .filter(|(_, deck)| deck.format == Some(COMMANDER_FORMAT))
                    .map(|(at, _)| DeckPick::At(at))
                    .collect(),
                Message::Deck,
            ),
            FormatPick::Constructed => (
                state.deck,
                std::iter::once(DeckPick::Random)
                    .chain(
                        (DECKS.iter().enumerate())
                            .filter(|(_, deck)| deck.format.is_none() && !deck.shared)
                            .map(|(at, _)| DeckPick::At(at)),
                    )
                    .collect(),
                Message::Deck,
            ),
        };
    Some(deck_picker(
        words,
        (Side::Own, &words.format(&Msg::screen_deck_legend())),
        (chosen, &offered, press),
        state.open == Some(Side::Own),
        card,
    ))
}

/// One deck dropdown under its `legend`: `chosen` among `offered`, whose rows send `press`.
/// While `open`, its list shows under it.
fn deck_picker(
    words: &Words,
    (side, legend): (Side, &str),
    (chosen, offered, press): (DeckPick, &[DeckPick], fn(DeckPick) -> Message),
    open: bool,
    card: Card,
) -> Element {
    let rows: Vec<MenuRow> = (offered.iter())
        .map(|&pick| {
            let mut row = MenuRow::new(&deck_title(words, pick));
            row.checked = pick == chosen;
            row.action = Some(Action::new(press(pick)));
            row
        })
        .collect();
    card.row(
        legend,
        card.dropdown(
            legend,
            &deck_title(words, chosen),
            open.then_some(rows.as_slice()),
            Action::new(Message::Dropdown(side)),
        ),
    )
}
