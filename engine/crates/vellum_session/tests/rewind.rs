//! Rewinding a game (`Sessions::rewind`, `Game::rewound`): its record cut back to an earlier
//! decision or a turn's beginning, the save as it was kept beside it, and the agents' seeds or
//! chance given fresh streams where asked.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use vellum_cards::CARDS;
use vellum_cards::decks::test_pairing;
use vellum_session::fault;
use vellum_session::replay::Entry;
use vellum_session::save::Chosen;
use vellum_session::{
    CandidateIndex, Game, PlayerView, ReplayFile, Rewind, RewindTo, Seat, SessionId, Sessions,
    StartGame, Status, StopsSetting,
};

const SESSION: SessionId = SessionId(1);

/// A game against the random agent between the two fixed test decks, shuffled by `seed`, the
/// human asked at every priority.
fn start(seed: u64) -> StartGame {
    StartGame {
        format: vellum_session::Format::CONSTRUCTED,
        seed,
        decks: (test_pairing(seed).iter())
            .map(|d| {
                d.list
                    .iter()
                    .map(|&(n, name)| (n, name.to_owned()))
                    .collect()
            })
            .collect(),
        human: Some(Seat::P0),
        agents: StartGame::others(2, Some(Seat::P0), "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
    }
}

fn to_human(game: &mut Game) -> PlayerView {
    let mut last = None;
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    last.expect("the game plays on from where it is")
}

/// The human's open decision in `view`: its id and how many candidates it has.
fn deciding(view: &PlayerView) -> (vellum_session::DecisionId, usize) {
    let Status::Deciding { decision } = &view.status else {
        panic!("the human is not deciding: {:?}", view.status);
    };
    (decision.id, decision.candidates.len())
}

/// Answers the open decision of `game` with its first candidate.
fn pass(game: &mut Game, view: &PlayerView) -> PlayerView {
    let (id, _) = deciding(view);
    game.choose(game.answer(id, CandidateIndex(0)).unwrap());
    to_human(game)
}

/// The answers of the agent in seat 1 in `log`, in order.
fn agent_answers(log: &[Entry]) -> Vec<&Chosen> {
    (log.iter())
        .filter_map(|entry| match entry {
            Entry::Choice(c) if c.what.as_ref().is_some_and(|w| w.player == 1) => Some(c),
            _ => None,
        })
        .collect()
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = (std::fs::read_dir(dir).unwrap())
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn rewinding_past_an_answer_that_panics_lets_the_game_play_on() {
    // A game played to a decision with a choice to make, answered with its last candidate,
    // and on to the human's next decision, where it is saved.
    let mut game = Game::new(&CARDS, &start(3), SESSION).unwrap();
    let mut view = to_human(&mut game);
    while deciding(&view).1 < 2 {
        view = pass(&mut game, &view);
    }
    let (id, candidates) = deciding(&view);
    let logged = game.replay().log.len();
    game.choose(
        game.answer(id, CandidateIndex(candidates as u16 - 1))
            .unwrap(),
    );
    let answer = game.replay().log[logged].clone();
    view = to_human(&mut game);
    assert!(matches!(view.status, Status::Deciding { .. }));
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("1000.000000000-3.json");
    game.replay().save(&save).unwrap();

    // An engine bug that answer sets off: resuming the save panics as it replays it.
    fault::panic_on_answer(answer.clone());
    let file = ReplayFile::load(&save, &CARDS).unwrap();
    let resumed = catch_unwind(AssertUnwindSafe(|| {
        Game::from_replay(&CARDS, &file, SESSION)
    }));
    assert!(
        resumed.is_err(),
        "the answer panics again as the save resumes"
    );

    // Rewound one decision, with no game in progress, the save no longer holds the answer.
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    let rewound = (sessions.rewind(
        Some("1000.000000000-3"),
        &Rewind {
            to: RewindTo::Decisions(1),
            reroll: false,
            reshuffle: false,
        },
    ))
    .unwrap();
    assert_eq!(
        rewound.session, None,
        "a save with no game is only rewritten"
    );
    assert_eq!(rewound.path, save);
    assert_eq!(
        files(dir.path()),
        ["1000.000000000-3.before-1.json", "1000.000000000-3.json"]
    );
    assert_eq!(ReplayFile::load(&rewound.before, &CARDS).unwrap(), file);
    let cut = ReplayFile::load(&save, &CARDS).unwrap();
    assert_eq!(cut.log[..], file.log[..logged]);

    // The rewound save resumes at the decision the answer was given to, and answered
    // differently, the game plays on to the human's next decision.
    let resumed = sessions.resume_save("1000.000000000-3").unwrap();
    assert!(resumed.session.is_some());
    let at = sessions.current().unwrap().view;
    let (id, again) = deciding(&at);
    assert_eq!(again, candidates, "the same decision is open again");
    sessions.choose(id, CandidateIndex(0)).unwrap();
    let next = sessions.current().unwrap().view;
    assert_ne!(deciding(&next).0, id, "the game played on");
    fault::disarm_panic_on_answer();
    sessions.close();
    assert!(
        !files(dir.path())
            .iter()
            .any(|f| f.starts_with("unreadable")),
        "{:?}",
        files(dir.path())
    );
}

/// The agent's first answer after the human passes at the open decision of the game `start(seed)`
/// played by passing to the human's `passes`th decision, in the game as it was, rewound with no
/// change, and rewound with a reroll: each rewind made through the sessions, on the game in
/// progress.
fn agent_next(seed: u64, passes: usize, reroll: bool) -> Option<Chosen> {
    let dir = tempfile::tempdir().unwrap();
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    sessions.start_game(&start(seed), None).unwrap();
    for _ in 0..passes {
        let (id, _) = deciding(&sessions.current().unwrap().view);
        sessions.choose(id, CandidateIndex(0)).unwrap();
    }
    let rewound = (sessions.rewind(
        None,
        &Rewind {
            to: RewindTo::Decisions(0),
            reroll,
            reshuffle: false,
        },
    ))
    .unwrap();
    assert!(rewound.session.is_some(), "the game in progress resumes");
    let before = sessions.current_replay().unwrap().log.len();
    let (id, _) = deciding(&sessions.current().unwrap().view);
    sessions.choose(id, CandidateIndex(0)).unwrap();
    let log = sessions.current_replay().unwrap().log;
    sessions.close();
    agent_answers(&log[before..]).first().map(|&c| c.clone())
}

#[test]
fn a_reroll_changes_the_agents_next_choice() {
    // Without a reroll, the rewound game's agent answers as the seed made it answer; with one,
    // at some point of the game it answers otherwise.
    let rerolled = (1..20).find(|&passes| {
        let known = agent_next(5, passes, false);
        let again = agent_next(5, passes, false);
        assert_eq!(known, again, "a rewind with no reroll changes nothing");
        known.is_some() && agent_next(5, passes, true) != known
    });
    assert!(rerolled.is_some(), "no reroll changed the agent's choice");
}

#[test]
fn rewinding_to_a_turn_lands_at_its_checkpoint() {
    let mut game = Game::new(&CARDS, &start(7), SESSION).unwrap();
    let mut view = to_human(&mut game);
    for _ in 0..60 {
        if !matches!(view.status, Status::Deciding { .. }) {
            break;
        }
        view = pass(&mut game, &view);
    }
    let log = &game.replay().log;
    let at = (log.iter())
        .rposition(|e| matches!(e, Entry::Checkpoint(c) if c.turn == 3))
        .expect("the game reached turn 3");
    let rewind = Rewind {
        to: RewindTo::Turn(3),
        reroll: false,
        reshuffle: true,
    };
    let (rewound, _) = game.rewound(&rewind, SessionId(2)).unwrap();
    let replayed = &rewound.replay().log;
    assert_eq!(replayed[..=at], log[..=at]);
    assert_eq!(replayed[at + 1], Entry::ChanceReset);
    assert!(rewound.replay().edited);
    assert_eq!(rewound.state().turn().number(), 3);
    let missing = Rewind {
        to: RewindTo::Turn(99),
        ..rewind
    };
    assert!(game.rewound(&missing, SessionId(3)).is_err());
}
