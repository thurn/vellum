//! The main menu and the Single Player form share the same page frame.

mod menu;
mod multiplayer;

use super::super::settings::Message as SettingsMessage;
use super::{
    DeckPick, FormatPick, Inputs, Message, OPPONENTS, Screen, Side, State, effort_label, seed,
};
use game_table::words::Words;
use kit_base::tokens::space;
use kit_ui::element::{Action, Align, Element, column};
use kit_ui::widgets::amethyst::Card;
use kit_ui::widgets::{FieldState, MenuRow};
use vellum_messages::Msg;
use vellum_protocol::{COMMANDER_FORMAT, DECKS};

pub(super) fn start(state: &State, input: &Inputs) -> Element {
    menu::view(input.page, state, input)
}

struct Chosen {
    /// Whether an engine game goes on, which a new game concedes first.
    going_on: bool,
    /// The seed field, with its placeholder.
    seed_state: FieldState,
    /// Whether the seed field holds a seed or nothing.
    seed_ok: bool,
    /// Whether the start button can be pressed: the host has offered an opponent and the seed is
    /// good.
    startable: bool,
}

impl Chosen {
    fn of(state: &State, input: &Inputs) -> Self {
        let words = input.words;
        let going_on = input.in_progress;
        let mut seed_state = input.fields.get(super::SEED);
        words
            .format(&Msg::screen_random())
            .clone_into(&mut seed_state.placeholder);
        let seed_ok = seed(&seed_state.text).is_ok();
        let startable = state.agent.is_some() && seed_ok;
        Self {
            going_on,
            seed_state,
            seed_ok,
            startable,
        }
    }
}

fn deck_title(words: &Words, pick: DeckPick) -> String {
    pick.deck().map_or_else(
        || words.format(&Msg::screen_random_deck()),
        |deck| deck.title.to_owned(),
    )
}

/// Commander uses one deck choice. A shared library also has no separate opponent deck.
fn deck_pickers(words: &Words, state: &State, card: Card) -> Element {
    let decks = column()
        .name("decks")
        .align_self(Align::Stretch)
        .shrink(0.0)
        .min_width(0.0)
        .gap(space::S);
    // A Commander deck plays only its own format, against the other decks of it, which the
    // session picks, so the constructed lists leave them out.
    let every = (DECKS.iter().enumerate())
        .filter(|(_, deck)| deck.format.is_none())
        .map(|(at, deck)| (DeckPick::At(at), deck.shared));
    let own: Vec<DeckPick> = std::iter::once(DeckPick::Random)
        .chain(every.clone().map(|(pick, _)| pick))
        .collect();
    let constructed: Vec<DeckPick> = std::iter::once(DeckPick::Random)
        .chain(every.filter(|(_, shared)| !shared).map(|(pick, _)| pick))
        .collect();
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
    let theirs = (!state.deck.deck().is_some_and(|deck| deck.shared)).then(|| {
        picker(
            Side::Opponent,
            Msg::screen_opponent_deck_legend(),
            state.opponent_deck,
            &constructed,
            Message::OpponentDeck,
        )
    });
    decks
        .child(picker(
            Side::Own,
            Msg::screen_deck_legend(),
            state.deck,
            &own,
            Message::Deck,
        ))
        .children(theirs)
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
