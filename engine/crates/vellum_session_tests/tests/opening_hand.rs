//! The actions of an opening hand, asked after the mulligans and before the first turn: Arena's
//! "Opening Hand Actions", which opens with every card that can act picked and takes the
//! actions still picked by its one button.

use crate::play;

use play::{Play, cards};
use vellum_cards::names::{GEMSTONE_CAVERNS, ISLAND, LEYLINE_OF_THE_VOID};
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};

/// The second player keeps a hand that holds Gemstone Caverns and Leyline of the Void, both of
/// which can act from it on the draw.
const ON_THE_DRAW: Scenario = Scenario::new("two opening hand actions on the draw")
    .pregame(P1)
    .library(
        P0,
        &[
            GEMSTONE_CAVERNS,
            LEYLINE_OF_THE_VOID,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
        ],
    )
    .library(P1, &[ISLAND; 8]);

/// The human's game kept, to the opening hand's actions.
fn to_the_actions() -> Play {
    let mut play = Play::scenario(&ON_THE_DRAW);
    while !play.decision().prompt.is(Purpose::OpeningHand) {
        assert!(play.decision().prompt.is(Purpose::Mulligan));
        play.choose(|c| *c == Candidate::Keep);
    }
    play
}

/// Both cards open picked. A click on one takes it away, and the button takes the action of
/// the card still picked, as picking that card and then the end does.
#[test]
fn opening_hand_actions_open_picked_and_a_click_takes_one_away() {
    let mut play = to_the_actions();
    let caverns = play.named(GEMSTONE_CAVERNS, ZoneName::Hand, Side::YOU)[0];
    let leyline = play.named(LEYLINE_OF_THE_VOID, ZoneName::Hand, Side::YOU)[0];
    assert_eq!(
        play.prompt(),
        format!(
            "pick opening-hand: Opening Hand Actions\n\
             picked 2 of 0..2: #{leyline} #{caverns}\n\
             selected {}\n\
             confirm[Submit]*\n",
            cards(&[leyline, caverns]),
        )
    );
    play.on(leyline).unwrap();
    assert_eq!(play.press(ButtonId::Confirm), None);
    let mut picked = to_the_actions();
    picked.choose(|c| *c == Candidate::Object { slot: caverns });
    picked.choose(|c| *c == Candidate::Done);
    assert_eq!(play.game.state(), picked.game.state());
    assert!(play.decision().prompt.is(Purpose::Choose));
    assert_eq!(
        play.named(GEMSTONE_CAVERNS, ZoneName::Battlefield, Side::YOU),
        [caverns]
    );
    assert_eq!(
        play.named(LEYLINE_OF_THE_VOID, ZoneName::Hand, Side::YOU),
        [leyline]
    );
}

mod best_of_three {
    use vellum_cards::{
        CARDS,
        names::{MOUNTAIN, SWAMP},
    };
    use vellum_engine::Outcome;
    use vellum_protocol::match_play::{DeckSplit, MatchId};
    use vellum_search::Budget;
    use vellum_session::fair::{Fairness, fair_seed};
    use vellum_session::protocol::Kind;
    use vellum_session::replay::Entry;
    use vellum_session::{
        CandidateIndex, Game, MatchState, ReplayFile, SessionId, Status, start_match,
    };

    use super::*;

    fn opening(human_opponent: bool) -> MatchState {
        let mut start = start_match("dimir-hogaak", None, "greedy", 17).unwrap();
        start.decks = vec![
            vec![(60, ISLAND.to_owned())],
            vec![(60, MOUNTAIN.to_owned())],
        ];
        start.sideboards = vec![vec![(15, SWAMP.to_owned())], vec![]];
        if human_opponent {
            start.humans.push(P1);
            start.agents.clear();
        }
        MatchState::new(MatchId(1), SessionId(1), start).unwrap()
    }

    fn deal(state: &MatchState) -> Game {
        Game::for_match(&CARDS, state, Budget::DEFAULT).unwrap()
    }

    fn advance(state: &mut MatchState, splits: [DeckSplit; 2]) {
        let game = state.game;
        state.submitted = splits.map(Some);
        assert!(state.advance(game, SessionId(game.0 + 1)));
    }

    #[test]
    fn best_of_three_deal_one_uses_the_fair_seed_and_coin_flip() {
        let mut state = opening(true);
        state.opening.seed = fair_seed(
            &CARDS,
            &state.opening,
            Fairness {
                deals: 2,
                playouts: 2,
                limit: None,
            },
        )
        .unwrap();
        let mut game = deal(&state);
        let mut ordinary = Game::new(&CARDS, &state.opening, state.game).unwrap();
        let view = game.next_view().unwrap();
        let ordinary_view = ordinary.next_view().unwrap();
        assert_eq!(game.replay().seed, state.opening.seed);
        assert_eq!(game.replay().decks, state.opening.decks);
        assert_eq!(game.replay().sideboards, state.opening.sideboards);
        assert_eq!(view.turn, ordinary_view.turn);
        assert!(view.turn.flip_winner.is_some());
    }

    #[test]
    fn best_of_three_deal_one_keeps_its_chooser_at_a_rewound_checkpoint() {
        use vellum_session::{Rewind, RewindTo};

        let mut state = opening(true);
        let mut game = deal(&state);
        for _ in 0..3 {
            while game.next_view().is_some() {}
            let id = game.open().unwrap().id();
            // Play, then both seats keep their hands.
            game.choose(game.answer(id, CandidateIndex(0)).unwrap());
        }
        while game.next_view().is_some() {}

        let rewound = game
            .replay()
            .rewound(&Rewind {
                to: RewindTo::Turn(1),
                reroll: false,
                reshuffle: false,
            })
            .unwrap();
        assert!(rewound.from.is_some());
        let (resumed, view) = Game::replay_exactly(&CARDS, &rewound, state.game).unwrap();
        assert_eq!(view.turn.flip_winner, None);
        assert_eq!(resumed.replay().chooser, game.replay().chooser);
        assert!(state.score(state.game, Some(Outcome::Draw), resumed.replay()));
    }

    #[test]
    fn best_of_three_deal_after_a_win_or_draw_replays_the_rebuilt_opening() {
        for (winner, chooser, answer, starts) in [
            (P0, P1, Candidate::Play, Side::OPPONENT),
            (P1, P0, Candidate::Draw, Side::OPPONENT),
        ] {
            let mut state = opening(true);
            let opener = deal(&state);
            assert!(state.score(state.game, Some(Outcome::Win(winner)), opener.replay()));
            let mut splits = state.committed.clone();
            splits[0] = DeckSplit {
                main: vec![(45, ISLAND.to_owned()), (15, SWAMP.to_owned())],
                sideboard: vec![(15, ISLAND.to_owned())],
            };
            advance(&mut state, splits.clone());

            let mut game = deal(&state);
            let view = game.next_view().unwrap();
            assert_eq!(view.turn.flip_winner, None);
            assert_eq!(view.turn.starting, None);
            assert_eq!(game.open().unwrap().decider(), Some(chooser));
            let opening = game.view_for(chooser);
            let Status::Deciding { decision } = opening.status else {
                panic!("the previous loser must get the opening choice");
            };
            assert!(decision.prompt.is(Purpose::PlayOrDraw));
            assert_eq!(decision.candidates[0].option, Candidate::Play);
            assert_eq!(decision.candidates[1].option, Candidate::Draw);
            let index = CandidateIndex(u16::from(answer == Candidate::Draw));
            game.choose(game.answer(decision.id, index).unwrap());
            while game.next_view().is_some() {}
            let mulligan = game.view_for(game.open().unwrap().decider().unwrap());
            let Status::Deciding { decision } = mulligan.status else {
                panic!("the starting player must get a mulligan choice");
            };
            assert!(decision.prompt.is(Purpose::Mulligan));
            let live = game.view();
            assert_eq!(live.turn.starting, Some(starts));
            let file = game.replay();
            assert_eq!(file.seed, state.opening.seed + 1);
            assert_eq!(file.chooser, Some(chooser.get()));
            for (seat, split) in splits.iter().enumerate() {
                assert_eq!(file.decks[seat], split.main);
                assert_eq!(file.sideboards[seat], split.sideboard);
            }
            assert!(!file.log.iter().any(|e| matches!(e, Entry::Flip { .. })));

            let saved: ReplayFile =
                serde_json::from_str(&serde_json::to_string(file).unwrap()).unwrap();
            let (replayed, resumed) = Game::replay_exactly(&CARDS, &saved, state.game).unwrap();
            assert_eq!(resumed.turn, live.turn);
            assert_eq!(resumed.players, live.players);
            assert_eq!(resumed.objects, live.objects);
            assert_eq!(replayed.replay().chooser, file.chooser);

            assert!(state.score(state.game, Some(Outcome::Draw), file));
            advance(&mut state, splits);
            let mut game = deal(&state);
            assert_eq!(game.replay().seed, state.opening.seed + 2);
            assert_eq!(game.next_view().unwrap().turn.flip_winner, None);
            assert_eq!(game.open().unwrap().decider(), Some(chooser));
        }
    }

    #[test]
    fn best_of_three_deal_gives_the_agent_its_choice_before_opening_hands() {
        let mut state = opening(false);
        let opener = deal(&state);
        assert!(state.score(state.game, Some(Outcome::Win(P0)), opener.replay()));
        let splits = state.committed.clone();
        advance(&mut state, splits);

        let mut game = deal(&state);
        let before = game.next_view().unwrap();
        assert!(matches!(before.status, Status::Thinking));
        assert_eq!(before.waiting_for, Some(Side::OPPONENT));
        assert_eq!(before.turn.starting, None);
        assert_eq!(before.turn.flip_winner, None);

        let after = game.next_view().unwrap();
        assert!(after.turn.starting.is_some());
        assert_eq!(after.turn.flip_winner, None);
        assert_eq!(game.replay().chooser, Some(P1.get()));
        assert_eq!(game.replay().agents, [(P1.get(), "greedy".to_owned())]);
        assert_eq!(
            vellum_session::ai::latest(&game.agent_moves())
                .last()
                .unwrap()
                .kind,
            Kind::PlayOrDraw
        );
    }
}
