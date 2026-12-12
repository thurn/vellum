//! The seat names, scores and turn order shown in the lobby.

use super::{counts, say};
use game_table::words::Words;
use vellum_messages::Msg;
use vellum_protocol::ipc::LobbyView;

/// A seat's name, or what a seat with none is called.
fn seat_name(name: Option<&str>, words: &Words) -> String {
    name.map_or_else(|| say(words, Msg::screen_lobby_guest()), str::to_owned)
}

pub(super) fn seats<'a>(view: &'a LobbyView, words: &'a Words) -> impl Iterator<Item = Msg> + 'a {
    view.seats.iter().map(move |seat| {
        let name = seat_name(seat.name.as_deref(), words);
        let deck = if seat.loaded {
            counts(seat.main_count, seat.side_count)
        } else {
            Msg::screen_lobby_no_deck()
        };
        if seat.seat.0 == 1 && seat.ready {
            Msg::screen_lobby_seat_ready(name, deck)
        } else {
            Msg::screen_lobby_seat(name, deck)
        }
    })
}

pub(super) fn score(view: &LobbyView) -> Msg {
    let score: Vec<String> = view
        .seats
        .iter()
        .map(|seat| seat.wins.to_string())
        .collect();
    Msg::screen_lobby_match_score(score.join("–"))
}

pub(super) fn result(view: &LobbyView, words: &Words) -> Option<Msg> {
    (view.game_number > 1).then(|| {
        let winner = (view.seats.iter()).find(|seat| Some(seat.seat) == view.last_winner);
        winner.map_or_else(Msg::screen_lobby_no_result, |seat| {
            let name = seat_name(seat.name.as_deref(), words);
            Msg::screen_lobby_won_game(name, (view.game_number - 1).to_string())
        })
    })
}

/// The name of who plays first: the named seat, or by default a roll, or after a game the
/// loser's choice.
pub(super) fn first_name(view: &LobbyView, words: &Words) -> String {
    match view.settings.first {
        Some(first) => (view.seats.iter())
            .find(|seat| seat.seat == first)
            .and_then(|seat| seat.name.clone())
            .unwrap_or_else(|| say(words, Msg::screen_lobby_guest())),
        None if view.last_winner.is_some() => say(words, Msg::screen_lobby_loser_chooses()),
        None => say(words, Msg::screen_lobby_roll()),
    }
}
