//! The main menu and the Single Player form share the same page frame.

mod menu;

use super::deck::Setup;
use vellum_messages::Msg;
use vellum_protocol::SessionId;

use super::super::settings::Message as SettingsMessage;
use super::{DeckPick, FormatPick, Inputs, Message, Screen, Side, State, effort_label};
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

/// Both sides choose a deck for a match. A pod offers just the player's deck.
fn deck_pickers(words: &Words, state: &State, card: Card) -> Element {
    let decks = column()
        .name("decks")
        .align_self(Align::Stretch)
        .shrink(0.0)
        .min_width(0.0);
    let Some(chosen) = state.chosen(state.format) else {
        return decks;
    };
    let offered: Vec<_> = state.format.picks().collect();
    let picker = |side, legend: Msg, chosen, press: fn(DeckPick) -> Message| {
        deck_picker(
            words,
            (side, &words.format(&legend)),
            (chosen, &offered, press),
            state.open == Some(side),
            card,
        )
    };
    let decks = decks.child(picker(
        Side::Own,
        Msg::screen_deck_legend(),
        chosen,
        Message::Deck,
    ));
    let opponent =
        (state.opponent_chosen(state.format)).filter(|_| state.format.setup == Setup::Match);
    if let Some(opponent) = opponent {
        decks.child(preferences::rule()).child(picker(
            Side::Opponent,
            Msg::screen_opponent_deck_legend(),
            opponent,
            Message::OpponentDeck,
        ))
    } else {
        decks
    }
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
            let mut row = MenuRow::new(&pick.title(words));
            row.checked = pick == chosen;
            row.action = Some(Action::new(press(pick)));
            row
        })
        .collect();
    card.row(
        legend,
        card.dropdown(
            legend,
            &chosen.title(words),
            open.then_some(rows.as_slice()),
            Action::new(Message::Dropdown(side)),
        ),
    )
}
