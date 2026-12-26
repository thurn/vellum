//! A game played for ante in a session: it starts against an agent, its replay reaches the same
//! state, a position of it keeps the ante zone and each card's owner, and a shared deck is
//! refused.

use std::sync::mpsc::channel;

use vellum_cards::CARDS;
use vellum_engine::{Large, Seat, State};
use vellum_protocol::{DECKS, StartRequest};
use vellum_session::checkpoint::{self, Checkpoint};
use vellum_session::replay::Entry;
use vellum_session::{
    Game, PlayerView, ReplayFile, SessionError, SessionId, Sessions, StartGame, StopsSetting,
    start_game,
};

const SESSION: SessionId = SessionId(1);

/// A game of two test decks for ante, the random agent in the other seat.
fn for_ante(seed: u64) -> StartGame {
    StartGame {
        ante: true,
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        ..start_game("dimir-hogaak", "random", seed).unwrap()
    }
}

/// The game `start` begins after 60 of the human's decisions, and its latest view.
fn played(start: &StartGame) -> (Game, PlayerView) {
    let mut game = Game::new(&CARDS, start, SESSION).unwrap();
    game.set_stand_in("random").unwrap();
    let mut last = None;
    for _ in 0..60 {
        while let Some(view) = game.next_view() {
            last = Some(view);
        }
        game.answer_by_stand_in();
    }
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    (game, last.unwrap())
}

/// The board as the first turn of `file` began.
fn first_board(file: &ReplayFile) -> &Checkpoint {
    (file.log.iter())
        .find_map(|e| match e {
            Entry::Checkpoint(c) => Some(&**c),
            _ => None,
        })
        .expect("a turn began")
}

#[test]
fn a_game_for_ante_replays_to_the_same_state() {
    let (game, last) = played(&for_ante(5));
    let text = game.replay().to_bytes().unwrap();
    let file: ReplayFile = serde_json::from_slice(&text).unwrap();
    assert!(file.ante);
    for side in &first_board(&file).players {
        assert_eq!(side.ante.len(), 1, "each player antes one card");
    }
    let (resumed, view) = Game::from_replay(&CARDS, &file, SESSION).unwrap();
    assert_eq!(view, last);
    assert_eq!(resumed.replay().log, file.log);
}

#[test]
fn a_position_keeps_the_ante_zone_and_each_cards_owner() {
    let start = for_ante(5);
    let (game, _) = played(&start);
    let board = first_board(game.replay());
    let (table, _) = ReplayFile::dealt(&start).setup(&CARDS).unwrap();
    let mut s = checkpoint::start::<Large>(&table, board, 3).unwrap();
    // The second player gains a card of the first's hand, one on the battlefield, one of the
    // library and the card the first player anted.
    let (p0, p1) = (Seat::P0, Seat::ALL[1]);
    let anted = (s.ante_zone())
        .filter(|slot| s.object(slot).owner() == Some(p0))
        .sole()
        .expect("the first player's ante");
    s.set_card_owner(anted, p1).unwrap();
    let hand = s
        .zone(vellum_engine::ZoneKey::Of(p0, vellum_engine::Zone::Hand))
        .sorted(|slot| slot);
    s.set_card_owner(hand[0], p1).unwrap();
    s.set_card_owner(hand[1], p1).unwrap();
    s.board()
        .place(hand[1], vellum_engine::Zone::Battlefield)
        .unwrap();
    let top = *s.library(p0).last().unwrap();
    s.set_card_owner(top, p1).unwrap();
    // Neither state has begun its turn, so each board is given the turn it was arranged for.
    let of = |s: &State<Large>| Checkpoint {
        turn: board.turn,
        ..Checkpoint::of(&table, s)
    };
    let saved = of(&s);
    assert_eq!(saved.players[1].ante.len(), 2);
    assert_eq!(saved.players[1].gained.len(), 3);
    assert!(saved.battlefield.iter().any(|b| b.first == Some(0)));

    let text = serde_json::to_string(&saved).unwrap();
    let read: Checkpoint = serde_json::from_str(&text).unwrap();
    let restored = checkpoint::start::<Large>(&table, &read, 9).unwrap();
    let again = of(&restored);
    assert_eq!(saved.difference(&table, &again), None);
}

#[test]
fn a_game_not_for_ante_saves_no_ante_field_and_a_file_without_one_reads() {
    let start = StartGame {
        ante: false,
        ..for_ante(5)
    };
    let (game, last) = played(&start);
    let text = String::from_utf8(game.replay().to_bytes().unwrap()).unwrap();
    assert!(!text.contains("\"ante\""), "an old file is one without it");
    let file: ReplayFile = serde_json::from_str(&text).unwrap();
    assert!(!file.ante);
    let (_, view) = Game::from_replay(&CARDS, &file, SESSION).unwrap();
    assert_eq!(view, last);
}

#[test]
fn a_shared_deck_is_not_played_for_ante() {
    let shared = DECKS.iter().find(|deck| deck.shared).unwrap();
    let (send, _updates) = channel();
    let sessions = Sessions::new(&CARDS, None, move |update| {
        let _ = send.send(update);
    });
    let refused = sessions.start(&StartRequest {
        agent: "random".to_owned(),
        seed: Some(7),
        fair: false,
        deck: shared.key.to_owned(),
        opponent_deck: None,
        work: None,
        format: None,
        opponents: None,
        ante: true,
    });
    assert!(
        matches!(refused, Err(SessionError::Deck { .. })),
        "{refused:?}"
    );
}
