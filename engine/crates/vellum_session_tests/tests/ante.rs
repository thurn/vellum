//! A game played for ante in a session: it starts against an agent, its replay reaches the same
//! state, a position of it keeps the ante zone and each card's owner, a shared deck is refused,
//! and a target among anted cards says whose each card is.

use std::sync::mpsc::channel;

use vellum_cards::CARDS;
use vellum_cards::names::{DARKPACT, FOREST, MOUNTAIN, SWAMP};
use vellum_engine::TurnStep;
use vellum_engine::{Large, Seat, State};
use vellum_protocol::{DECKS, StartRequest};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::checkpoint::{self, Checkpoint};
use vellum_session::prompt::ShapeBody;
use vellum_session::protocol::{Side, ZoneName};
use vellum_session::replay::Entry;
use vellum_session::{
    Game, PlayerView, ReplayFile, SessionError, SessionId, Sessions, StartGame, StopsSetting,
    start_game,
};

use crate::common::english;
use crate::play::Play;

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
        mode: None,
        match_length: vellum_protocol::MatchLength::One,
        agent: "random".to_owned(),
        seed: Some(7),
        fair: false,
        deck: shared.key.to_owned(),
        opponent_deck: None,
        work: None,
        format: None,
        opponents: None,
        ante: true,
        supplements: Vec::new(),
    });
    assert!(
        matches!(refused, Err(SessionError::Deck { .. })),
        "{refused:?}"
    );
}

#[test]
fn a_target_among_anted_cards_says_whose_each_one_is() {
    const BOTH_ANTES: Scenario = Scenario::new("two antes")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[DARKPACT])
        .battlefield(P0, &[SWAMP; 3])
        .ante(P0, &[MOUNTAIN])
        .ante(P1, &[FOREST])
        .library(P0, &[SWAMP; 6])
        .library(P1, &[SWAMP; 6]);
    let mut play = Play::large(&BOTH_ANTES);
    let darkpact = play.named(DARKPACT, ZoneName::Hand, Side::YOU)[0];
    let yours = play.named(MOUNTAIN, ZoneName::Ante, Side::YOU)[0];
    let theirs = play.named(FOREST, ZoneName::Ante, Side::OPPONENT)[0];
    assert_eq!(play.on(darkpact), None);

    let prompt = &play.decision().prompt;
    let groups: Vec<_> = (prompt.tray_groups.iter())
        .map(|group| (english(&group.label), group.cards.clone()))
        .collect();
    assert_eq!(
        groups,
        [
            ("Your Ante".to_owned(), vec![yours]),
            ("Opponent's Ante".to_owned(), vec![theirs]),
        ]
    );
    let ShapeBody::Pick { tray, .. } = &prompt.body else {
        panic!("expected a pick among the anted cards");
    };
    assert_eq!(tray, &[yours, theirs]);
}

mod best_of_three {
    use super::*;
    use vellum_engine::{Outcome, Zone};
    use vellum_protocol::match_play::{
        CardCounts, MatchChange, MatchId, MatchPhase, SideboardError,
    };
    use vellum_session::{MatchState, perturb::Dealt};

    fn pile(n: u8, name: &str) -> CardCounts {
        vec![(n, name.to_owned())]
    }

    fn registered() -> StartGame {
        StartGame {
            decks: vec![pile(60, FOREST), pile(60, SWAMP)],
            sideboards: vec![vec![], pile(15, MOUNTAIN)],
            ..for_ante(5)
        }
    }

    #[test]
    fn ownership_ante_win_opens_sixteen_and_keeps_the_automatic_split_separate() {
        let start = registered();
        let mut state = MatchState::new(MatchId(3), SESSION, start.clone()).unwrap();
        let (mut game, _) = played(&start);
        assert!(!state.finish_game(&game).unwrap());
        let lost = game.concede().unwrap();
        assert_eq!(lost.settlement.len(), 1);
        assert_eq!(lost.settlement[0].name, FOREST);
        assert!(state.finish_game(&game).unwrap());
        assert!(!state.finish_game(&game).unwrap());
        assert_eq!(state.results.len(), 1);
        assert_eq!(state.wins, [0, 1]);
        assert_eq!(state.opening, start);
        assert_eq!(state.committed[0].main, pile(60, FOREST));
        assert_eq!(state.committed[1].sideboard, pile(15, MOUNTAIN));

        let result = &state.results[0];
        for seat in [P0, P1] {
            let view = game.view_for(seat);
            let transfer = &view.settlement[0];
            assert_eq!(
                result.changes_for(seat),
                [MatchChange::OwnershipTransfer {
                    name: FOREST.into(),
                    from: transfer.from,
                    to: transfer.to,
                }]
            );
        }
        let settled = state.settled.as_ref().unwrap();
        assert_eq!(settled.game, SESSION);
        let plans = settled.sideboards.as_ref().unwrap();
        let [loser, winner] = &settled.drafts;
        assert_eq!(loser.main, pile(59, FOREST));
        assert!(loser.sideboard.is_empty());
        assert_eq!(winner.main, pile(60, SWAMP));
        assert_eq!(
            winner.sideboard,
            [(15, MOUNTAIN.into()), (1, FOREST.into())]
        );
        let preview = plans.pool(P1).unwrap().preview(&winner.main, &[]).unwrap();
        assert_eq!(preview.sideboard_count, 16);
        assert_eq!(
            preview.error,
            Some(SideboardError::SideboardTooLarge { maximum: 15 })
        );
        let won = plans.fallback(P1).unwrap();
        assert_eq!(won.split.sideboard, pile(15, MOUNTAIN));
        assert_eq!(won.split.main, [(1, FOREST.into()), (60, SWAMP.into())]);
        let short = plans.fallback(P0).unwrap();
        assert_eq!(short.basic_additions.iter().map(|row| row.0).sum::<u8>(), 1);
        assert_eq!(
            plans
                .validate(
                    P0,
                    &short.split.main,
                    &short.basic_additions,
                    Some(&won.split)
                )
                .unwrap(),
            *short
        );

        // The next game uses the locked lists, including the match-only basic.
        state.submitted = [Some(short.split.clone()), Some(won.split.clone())];
        let next = SessionId(2);
        assert!(state.advance(SESSION, next));
        assert!(!state.finish_game(&game).unwrap());
        let mut replay = ReplayFile::dealt(&start);
        replay.seed = state.game_seed();
        replay.chooser = Some(P0.get());
        replay.decks = state.committed.iter().map(|s| s.main.clone()).collect();
        replay.sideboards = state
            .committed
            .iter()
            .map(|s| s.sideboard.clone())
            .collect();
        let (table, Dealt::Large(mut board)) = replay.setup(&CARDS).unwrap() else {
            panic!("ante uses Large")
        };
        let card = board.library(P0)[0];
        let name = board.definition_name(&table, card);
        board.board().place(card, Zone::Ante).unwrap();
        board.end_game(Outcome::Win(P1));
        assert!(state.finish_board(next, &replay, &table, &board).unwrap());
        assert_eq!(state.phase, MatchPhase::Finished);
        assert_eq!(state.results[1].transfers[0].name, name);
        let final_pools = state.settled.unwrap();
        assert_eq!(final_pools.game, next);
        assert!(final_pools.sideboards.is_none());
        assert_eq!(final_pools.drafts[1].main, state.committed[1].main);
        assert_eq!(
            final_pools.drafts[1].sideboard.last(),
            Some(&(1, name.to_owned()))
        );
    }

    #[test]
    fn ownership_draw_keeps_opposing_copies_and_only_permanent_changes() {
        let start = StartGame {
            decks: vec![pile(60, FOREST); 2],
            sideboards: vec![pile(1, FOREST), pile(2, MOUNTAIN)],
            ..for_ante(5)
        };
        let (game, _) = played(&start);
        let table = game.table();
        let mut board = game.large().unwrap().clone();
        let first = board.library(P0)[0];
        let second = board.library(P0)[1];
        let other = board.library(P1)[0];
        let controlled = board.library(P1)[1];
        board.board().place(controlled, Zone::Battlefield).unwrap();
        board.board().set_controller(controlled, P0);
        for index in 0..2 {
            let wished = board
                .prepare_sideboard_card(table, P1, index)
                .unwrap()
                .unwrap();
            board.board().place(wished, Zone::Hand).unwrap();
            if index == 0 {
                board.set_card_owner(wished, P0).unwrap();
            }
        }
        board.set_card_owner(first, P1).unwrap();
        board.set_card_owner(second, P1).unwrap();
        board.set_card_owner(other, P0).unwrap();
        board.end_game(Outcome::Draw);
        let mut state = MatchState::new(MatchId(4), SESSION, start).unwrap();
        assert!(
            state
                .finish_board(SESSION, game.replay(), table, &board)
                .unwrap()
        );
        assert!(
            !state
                .finish_board(SESSION, game.replay(), table, &board)
                .unwrap()
        );
        assert_eq!(state.wins, [0, 0]);
        let transfers = &state.results[0].transfers;
        assert_eq!(transfers.len(), 4);
        assert_eq!(
            transfers
                .iter()
                .filter(|t| t.from == P0.get() && t.name == FOREST)
                .count(),
            2
        );
        let [a, b] = &state.settled.as_ref().unwrap().drafts;
        assert_eq!(a.main, pile(58, FOREST));
        assert_eq!(a.sideboard, [(2, FOREST.into()), (1, MOUNTAIN.into())]);
        assert_eq!(b.main, pile(59, FOREST));
        assert_eq!(b.sideboard, [(1, MOUNTAIN.into()), (2, FOREST.into())]);
    }

    #[test]
    fn ownership_missing_outgoing_copy_cannot_be_paid_with_an_incoming_one() {
        let start = StartGame {
            decks: vec![pile(60, FOREST); 2],
            ..registered()
        };
        let (game, _) = played(&start);
        let mut board = game.large().unwrap().clone();
        let a = board.library(P0)[0];
        let b = board.library(P1)[0];
        board.set_card_owner(a, P1).unwrap();
        board.set_card_owner(b, P0).unwrap();
        board.end_game(Outcome::Draw);
        let mut state = MatchState::new(MatchId(5), SESSION, start).unwrap();
        state.committed[1].main = pile(60, SWAMP);
        assert_eq!(
            state.finish_board(SESSION, game.replay(), game.table(), &board),
            Err(SideboardError::OutsidePool {
                name: FOREST.into()
            })
        );
        assert_eq!(state.phase, MatchPhase::Playing);
        assert!(state.results.is_empty());
        assert!(state.settled.is_none());
        assert_eq!(state.committed[0].main, pile(60, FOREST));
    }
}

#[test]
fn best_of_three_outside_ante_won_land_is_playable_in_the_next_game() {
    use vellum_protocol::match_play::{MatchChange, MatchPhase};
    use vellum_session::protocol::Candidate;

    use crate::outside_casts::matches::{MatchGame, decision, duel};

    let mut opening = duel(7, &[(60, SWAMP)], &[]);
    opening.ante = true;
    let mut game = MatchGame::new(&opening);
    game.play_until(|_, open| open.candidates.iter().any(|c| c.option == Candidate::Keep));
    game.concede(P1);
    let view = game.match_view(P0);
    assert!(matches!(&view.changes[..], [
        MatchChange::OwnershipTransfer { name, from: Side::OPPONENT, to: Side::YOU }
    ] if name == FOREST));
    assert_eq!(
        view.sideboard.as_ref().unwrap().opening.sideboard,
        [(1, FOREST.to_owned())],
    );
    game.next_game(|[winner, loser]| {
        winner.main.push((1, FOREST.to_owned()));
        loser.basic_additions = vec![(1, FOREST.to_owned())];
        loser.main[0].0 += 1;
    });

    let forest = |view: &PlayerView, open: &vellum_session::protocol::DecisionView| {
        open.candidates.iter().position(|c| {
            matches!(c.option, Candidate::PlayLand { slot, .. } if view.objects.iter().any(|o|
                o.slot == slot && o.name.as_deref() == Some(FOREST)))
        })
    };
    game.play_until(|view, open| forest(view, open).is_some());
    let view = game.view(P0);
    game.choose(P0, forest(view, decision(view)).unwrap());
    assert!(game.view(P0).objects.iter().any(|o| o.owner == Side::YOU
        && o.zone == ZoneName::Battlefield
        && o.name.as_deref() == Some(FOREST)));
    game.concede(P1);
    assert_eq!(game.match_view(P0).phase, MatchPhase::Finished);

    let fresh = game.restart(&opening);
    assert_eq!(fresh.decks, opening.decks);
    assert_eq!(fresh.sideboards, opening.sideboards);
}
