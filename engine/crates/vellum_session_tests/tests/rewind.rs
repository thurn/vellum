//! Rewinding a game (`Sessions::rewind`, `Game::rewound`): its record cut back to an earlier
//! decision or a turn's beginning, the save as it was kept beside it, and the agents' seeds or
//! chance given fresh streams where asked.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use vellum_cards::CARDS;
use vellum_cards::decks::test_pairing;
use vellum_session::fault;
use vellum_session::replay::Entry;
use vellum_session::save::{Act, Chosen};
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
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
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

/// The latest turn that began with a control of a player waiting and in which a land was played
/// or a spell cast.
fn played_while_waiting(log: &[Entry]) -> Option<u16> {
    let (at, turn) = (log.iter().enumerate().rev()).find_map(|(at, e)| match e {
        Entry::Checkpoint(c) => (c.lingering.as_deref())
            .is_some_and(|words| words.starts_with("a waiting control"))
            .then_some((at, c.turn)),
        _ => None,
    })?;
    let play = |e: &Entry| {
        matches!(e, Entry::Choice(c) if matches!(
            c.what.as_ref().map(|what| &what.act),
            Some(Act::PlayLand { .. } | Act::Cast { .. })
        ))
    };
    let mut rest_of_turn = log[at + 1..]
        .iter()
        .take_while(|e| !matches!(e, Entry::Checkpoint(_)));
    rest_of_turn.any(play).then_some(turn)
}

/// A game in which the human activated Mindslaver at the opponent during the opponent's turn,
/// so the control still waited as the human's next turn began; and that turn. Rewinding to it
/// must keep the wait, which no board holds.
pub(crate) fn slaved() -> (Game, u16) {
    let mut config = start(1);
    let deck = vec![(36, "Island".to_owned()), (24, "Mindslaver".to_owned())];
    config.decks = vec![deck.clone(), deck];
    let mut game = Game::new(&CARDS, &config, SESSION).unwrap();
    let mut view = to_human(&mut game);
    for _ in 0..600 {
        if let Some(turn) = played_while_waiting(&game.replay().log) {
            return (game, turn);
        }
        let Status::Deciding { decision } = &view.status else {
            break;
        };
        let labels: Vec<String> = (decision.candidates.iter())
            .map(|c| crate::common::english(&c.label))
            .collect();
        let wanted = |part: &str| labels.iter().position(|l| l.contains(part));
        let theirs = game.state().turn().active() != Seat::P0;
        let index = wanted("Play Island")
            .or_else(|| theirs.then(|| wanted("Mindslaver: ")).flatten())
            .or_else(|| wanted("Cast Mindslaver"))
            .or_else(|| wanted("Opponent"))
            .unwrap_or(0);
        let index = u16::try_from(index).expect("a candidate's place fits");
        game.choose(game.answer(decision.id, CandidateIndex(index)).unwrap());
        view = to_human(&mut game);
    }
    panic!("no land played or spell cast in a turn that began with a control waiting");
}

#[test]
fn rewinding_keeps_a_waiting_mindslaver() {
    let (game, turn) = slaved();
    let rewind = Rewind {
        to: RewindTo::Turn(turn),
        reroll: false,
        reshuffle: false,
    };
    let (rewound, _) = game.rewound(&rewind, SessionId(2)).unwrap();
    assert!(
        rewound.replay().from.is_none(),
        "no board holds the waiting control, so the game replays up to the turn"
    );
    assert_eq!(rewound.state().turn().number(), turn);
    assert_eq!(
        rewound.state().waiting_control_words(),
        game.replay().log.iter().find_map(|e| match e {
            Entry::Checkpoint(c) if c.turn == turn => c.lingering.clone(),
            _ => None,
        })
    );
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
    let rewind = Rewind {
        to: RewindTo::Turn(3),
        reroll: false,
        reshuffle: true,
    };
    let (rewound, _) = game.rewound(&rewind, SessionId(2)).unwrap();
    assert_eq!(
        rewound.replay().from.as_deref().map(|c| c.turn),
        Some(3),
        "a standalone turn rewind replays from that turn's checkpoint"
    );
    let replayed = &rewound.replay().log;
    assert!(
        matches!(replayed.first(), Some(Entry::Checkpoint(c)) if c.turn == 3),
        "expected turn 3 checkpoint first, got {:?}",
        replayed.first()
    );
    assert!(
        matches!(replayed.get(1), Some(Entry::ChanceReset { seed }) if *seed != 0),
        "expected non-zero ChanceReset after checkpoint, got {:?}",
        replayed.get(1)
    );
    assert!(rewound.replay().edited);
    assert_eq!(rewound.state().turn().number(), 3);
    let missing = Rewind {
        to: RewindTo::Turn(99),
        ..rewind
    };
    assert!(game.rewound(&missing, SessionId(3)).is_err());
}

#[test]
fn turn_rewind_without_upkeep_priority_preserves_reseed_and_chance_reset() {
    // Under SMART stops, neither player gets Upkeep priority before the Draw step.
    let mut config = start(7);
    config.stops = StopsSetting::SMART;
    let mut game = Game::new(&CARDS, &config, SESSION).unwrap();
    let mut view = to_human(&mut game);
    while game.state().turn().number() < 4 && matches!(view.status, Status::Deciding { .. }) {
        view = pass(&mut game, &view);
    }
    assert!(
        game.state().turn().number() >= 4,
        "game should reach at least turn 4"
    );

    let rewind = Rewind {
        to: RewindTo::Turn(3),
        reroll: true,
        reshuffle: true,
    };
    let (mut rewound, view) = game.rewound(&rewind, SessionId(2)).unwrap();
    assert_eq!(rewound.state().turn().number(), 3);
    assert_eq!(rewound.replay().from.as_deref().map(|c| c.turn), Some(3));
    assert!(rewound.replay().edited);
    assert!(
        rewound
            .replay()
            .log
            .iter()
            .any(|e| matches!(e, Entry::Reseed { .. })),
        "Reseed must be preserved after turn rewind"
    );
    assert!(
        rewound
            .replay()
            .log
            .iter()
            .any(|e| matches!(e, Entry::ChanceReset { seed } if *seed != 0)),
        "ChanceReset must be preserved after turn rewind"
    );
    // Rewinding to turn 3 without Upkeep priority advances through Draw to a human decision.
    assert!(
        matches!(view.status, Status::Deciding { .. }),
        "expected game to reach a decision after turn rewind, got {:?}",
        view.status
    );
    // Playing past turn 3 into turn 4 and replaying the resulting save must reproduce cleanly.
    let mut after = view;
    while rewound.state().turn().number() < 4 && matches!(after.status, Status::Deciding { .. }) {
        after = pass(&mut rewound, &after);
    }
    let (replayed, _) = Game::replay_exactly(&CARDS, rewound.replay(), SessionId(3)).unwrap();
    assert_eq!(
        replayed.state().turn().number(),
        rewound.state().turn().number()
    );
}

#[test]
fn turn_rewind_with_lingering_checkpoint_replays_prefix_and_preserves_resets() {
    // Find a game under SMART stops that reaches a turn whose checkpoint has lingering off-board
    // state, so rewinding to that turn cannot start from `from: Some(cp)` and must replay the
    // prefix up to that checkpoint without failing on a missing Draw-step reveal.
    let (game, turn) = (0..30u64)
        .find_map(|seed| {
            let mut config = start(seed);
            config.stops = StopsSetting::SMART;
            let mut game = Game::new(&CARDS, &config, SESSION).unwrap();
            let mut view = to_human(&mut game);
            for _ in 0..80 {
                if !matches!(view.status, Status::Deciding { .. }) {
                    break;
                }
                view = pass(&mut game, &view);
            }
            let turn = game.replay().log.iter().rev().find_map(|e| match e {
                Entry::Checkpoint(cp) if cp.lingering.is_some() && cp.turn >= 2 => Some(cp.turn),
                _ => None,
            })?;
            Some((game, turn))
        })
        .expect("a game with a lingering checkpoint on turn >= 2");

    let rewind = Rewind {
        to: RewindTo::Turn(turn),
        reroll: true,
        reshuffle: true,
    };
    let cut = game.replay().rewound(&rewind).unwrap();
    assert!(
        cut.from.is_none(),
        "lingering checkpoint must keep prefix instead of setting `from`"
    );
    assert!(cut.edited);
    let (mut rewound, view) = Game::from_replay(&CARDS, &cut, SessionId(2)).unwrap();
    assert_eq!(rewound.state().turn().number(), turn);
    assert!(rewound.replay().edited);
    assert!(
        rewound
            .replay()
            .log
            .iter()
            .any(|e| matches!(e, Entry::Reseed { .. }))
    );
    assert!(
        rewound
            .replay()
            .log
            .iter()
            .any(|e| matches!(e, Entry::ChanceReset { .. }))
    );
    let next = if matches!(view.status, Status::Deciding { .. } | Status::Over { .. }) {
        view
    } else {
        to_human(&mut rewound)
    };
    assert!(matches!(
        next.status,
        Status::Deciding { .. } | Status::Over { .. }
    ));
}

#[test]
fn reshuffle_changes_upcoming_draws_and_diverges_across_repeated_turn_rewinds() {
    let mut config = start(7);
    config.stops = StopsSetting::SMART;
    let mut game = Game::new(&CARDS, &config, SESSION).unwrap();
    let mut view = to_human(&mut game);
    while game.state().turn().number() < 4 && matches!(view.status, Status::Deciding { .. }) {
        view = pass(&mut game, &view);
    }

    let library_cards = |g: &Game, seat: Seat| -> Vec<String> {
        g.state()
            .library(seat)
            .iter()
            .map(|&slot| g.state().definition_name(g.table(), slot).to_owned())
            .collect()
    };

    // Without reshuffle, the library order at turn 3 is fixed.
    let (plain, _) = game
        .rewound(
            &Rewind {
                to: RewindTo::Turn(3),
                reroll: false,
                reshuffle: false,
            },
            SessionId(2),
        )
        .unwrap();
    let plain_lib = library_cards(&plain, Seat::P0);

    // Three repeated turn-3 rewinds with `reshuffle: true` must each produce a distinct
    // ChanceReset seed and a different library order (and remain deterministic on replay).
    let reshuffle = Rewind {
        to: RewindTo::Turn(3),
        reroll: false,
        reshuffle: true,
    };
    let mut current = game;
    let mut seeds = Vec::new();
    let mut libs = Vec::new();
    for i in 0..3u32 {
        let (next, _) = current.rewound(&reshuffle, SessionId(10 + i)).unwrap();
        let seed = next
            .replay()
            .log
            .iter()
            .find_map(|e| match e {
                Entry::ChanceReset { seed } => Some(*seed),
                _ => None,
            })
            .expect("ChanceReset present");
        let lib = library_cards(&next, Seat::P0);
        // Replaying the saved rewound file must reproduce the exact same library order.
        let (replayed, _) = Game::replay_exactly(&CARDS, next.replay(), SessionId(20 + i)).unwrap();
        assert_eq!(library_cards(&replayed, Seat::P0), lib);
        seeds.push(seed);
        libs.push(lib);
        current = next;
    }

    assert_ne!(seeds[0], seeds[1], "second reshuffle must use a new seed");
    assert_ne!(seeds[1], seeds[2], "third reshuffle must use a new seed");
    assert_ne!(seeds[0], seeds[2], "third reshuffle must differ from first");
    assert_ne!(libs[0], plain_lib, "reshuffle must reorder unseen library");
    assert_ne!(
        libs[0], libs[1],
        "repeated reshuffle must change library order"
    );
    assert_ne!(
        libs[1], libs[2],
        "third reshuffle must change library order"
    );
}

#[test]
fn edited_flag_is_set_on_offline_rewind_and_preserved_across_checkpoint_rebuild() {
    let mut config = start(7);
    config.stops = StopsSetting::SMART;
    let mut game = Game::new(&CARDS, &config, SESSION).unwrap();
    let mut view = to_human(&mut game);
    while game.state().turn().number() < 4 && matches!(view.status, Status::Deciding { .. }) {
        view = pass(&mut game, &view);
    }

    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("1000.000000000-7.json");
    game.replay().save(&save).unwrap();
    assert!(!game.replay().edited);

    // Offline rewind with `reshuffle: true` writes `edited: true` to disk.
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    let rewound = sessions
        .rewind(
            Some("1000.000000000-7"),
            &Rewind {
                to: RewindTo::Turn(3),
                reroll: false,
                reshuffle: true,
            },
        )
        .unwrap();
    assert_eq!(rewound.session, None);
    let on_disk = ReplayFile::load(&save, &CARDS).unwrap();
    assert!(
        on_disk.edited,
        "offline rewind with reshuffle must write edited: true"
    );
    sessions.close();

    // Starting from `file.from` (a checkpoint rebuild) with `edited: true` and no Reseed/ChanceReset
    // in the log must still preserve `game.replay().edited == true`.
    let mut rebuilt_file = on_disk;
    rebuilt_file.log.clear();
    assert!(rebuilt_file.from.is_some());
    assert!(rebuilt_file.edited);
    let (rebuilt_game, _) = Game::from_replay(&CARDS, &rebuilt_file, SessionId(5)).unwrap();
    assert!(
        rebuilt_game.replay().edited,
        "Game::begin must preserve file.edited when starting from file.from"
    );
}

#[test]
fn reshuffle_preserves_known_library_cards_while_shuffling_unseen_cards() {
    let mut config = start(7);
    config.stops = StopsSetting::SMART;
    let mut game = Game::new(&CARDS, &config, SESSION).unwrap();
    let mut view = to_human(&mut game);
    while game.state().turn().number() < 4 && matches!(view.status, Status::Deciding { .. }) {
        view = pass(&mut game, &view);
    }

    // Rewind to turn 3 without reshuffle to inspect the top card of P0's library.
    let plain_file = game
        .replay()
        .rewound(&Rewind {
            to: RewindTo::Turn(3),
            reroll: false,
            reshuffle: false,
        })
        .unwrap();
    let (plain, _) = Game::from_replay(&CARDS, &plain_file, SessionId(2)).unwrap();
    let plain_lib: Vec<String> = plain
        .state()
        .library(Seat::P0)
        .iter()
        .map(|&slot| {
            plain
                .state()
                .definition_name(plain.table(), slot)
                .to_owned()
        })
        .collect();
    // `plain` has already advanced through P0's turn-3 Draw step, so `plain_lib.last()` is the
    // card that was at depth 1 in the turn-3 checkpoint. Mark that depth-1 card as known to P0
    // before applying ChanceReset and verify it still sits on top after turn 3's Draw step.
    let known_card = plain_lib.last().expect("non-empty library").clone();

    let mut file_with_known = plain_file;
    let cp = file_with_known
        .from
        .as_deref_mut()
        .expect("turn 3 checkpoint");
    cp.players[0].known.push(vellum_session::checkpoint::Known {
        depth: 1,
        card: known_card.clone(),
        by: vec![0],
    });
    file_with_known.log.push(Entry::ChanceReset { seed: 12345 });
    file_with_known.edited = true;

    let (reshuffled, _) = Game::from_replay(&CARDS, &file_with_known, SessionId(3)).unwrap();
    let reshuffled_lib: Vec<String> = reshuffled
        .state()
        .library(Seat::P0)
        .iter()
        .map(|&slot| {
            reshuffled
                .state()
                .definition_name(reshuffled.table(), slot)
                .to_owned()
        })
        .collect();
    assert_eq!(
        reshuffled_lib.last().map(String::as_str),
        Some(known_card.as_str()),
        "known depth-1 card must stay on top after ChanceReset and Draw"
    );
    assert_ne!(
        reshuffled_lib, plain_lib,
        "unseen cards below the known card must still be reshuffled"
    );
}

#[test]
fn invalid_rewind_leaves_live_game_running_and_disk_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    let session = sessions.start_game(&start(11), None).unwrap();
    let (id, _) = deciding(&sessions.current().unwrap().view);
    sessions.choose(id, CandidateIndex(0)).unwrap();

    let before_files = files(dir.path());
    let current_before = sessions.current().unwrap();
    assert_eq!(current_before.session, session);

    for invalid in [
        Rewind {
            to: RewindTo::Turn(99),
            reroll: false,
            reshuffle: false,
        },
        Rewind {
            to: RewindTo::Decisions(999),
            reroll: false,
            reshuffle: false,
        },
    ] {
        assert!(
            sessions.rewind(None, &invalid).is_err(),
            "invalid rewind {invalid:?} must fail"
        );
    }

    assert_eq!(
        files(dir.path()),
        before_files,
        "no backup file is written on invalid rewind"
    );
    let current_after = sessions.current().unwrap();
    assert_eq!(
        current_after.session, session,
        "the live game is still running with the same session"
    );
    let (next_id, _) = deciding(&current_after.view);
    sessions
        .choose(next_id, CandidateIndex(0))
        .expect("the live game still accepts decisions");
    sessions.close();
}

#[test]
fn unreplayable_rewind_leaves_save_and_live_game_intact() {
    // Offline save: rewind cuts back only one decision, leaving an earlier panicking answer in
    // the rewound log. Neither the original save nor its backup generation may be touched.
    let mut game = Game::new(&CARDS, &start(13), SESSION).unwrap();
    let mut view = to_human(&mut game);
    let first_logged = game.replay().log.len();
    view = pass(&mut game, &view);
    let first_answer = game.replay().log[first_logged].clone();
    let _view = pass(&mut game, &view);

    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("1000.000000000-13.json");
    let gen1 = dir.path().join("1000.000000000-13.1.json");
    game.replay().save(&save).unwrap();
    game.replay().save(&gen1).unwrap();
    let original_bytes = std::fs::read(&save).unwrap();

    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    fault::panic_on_answer(first_answer);
    let result = sessions.rewind(
        Some("1000.000000000-13"),
        &Rewind {
            to: RewindTo::Decisions(1),
            reroll: false,
            reshuffle: false,
        },
    );
    fault::disarm_panic_on_answer();
    assert!(result.is_err(), "an unreplayable rewind must fail");
    assert_eq!(
        std::fs::read(&save).unwrap(),
        original_bytes,
        "the original save must remain untouched"
    );
    assert_eq!(
        files(dir.path()),
        ["1000.000000000-13.1.json", "1000.000000000-13.json"],
        "no backup is created and existing generations stay intact"
    );

    // Live game: same panicking earlier answer leaves the running game intact.
    let live_dir = tempfile::tempdir().unwrap();
    let live = Sessions::new(&CARDS, Some(live_dir.path().to_owned()), |_| {}).on_calling_thread();
    let session = live.start_game(&start(13), None).unwrap();
    let first_live_logged = live.current_replay().unwrap().log.len();
    let (id, _) = deciding(&live.current().unwrap().view);
    live.choose(id, CandidateIndex(0)).unwrap();
    let first_live_answer = live.current_replay().unwrap().log[first_live_logged].clone();
    let (id, _) = deciding(&live.current().unwrap().view);
    live.choose(id, CandidateIndex(0)).unwrap();
    // The game saves on a thread of its own, so each list waits for the writes asked for.
    live.wait_for_saves();
    let live_files_before = files(live_dir.path());

    fault::panic_on_answer(first_live_answer);
    let live_result = live.rewind(
        None,
        &Rewind {
            to: RewindTo::Decisions(1),
            reroll: false,
            reshuffle: false,
        },
    );
    fault::disarm_panic_on_answer();
    assert!(
        live_result.is_err(),
        "an unreplayable live rewind must fail"
    );
    live.wait_for_saves();
    assert_eq!(files(live_dir.path()), live_files_before);
    let still_live = live.current().unwrap();
    assert_eq!(still_live.session, session);
    let (next_id, _) = deciding(&still_live.view);
    live.choose(next_id, CandidateIndex(0))
        .expect("the live game still accepts decisions");
    live.close();
}

#[test]
fn rewind_falls_back_to_rolling_generations_and_clears_stale_backups() {
    let mut game = Game::new(&CARDS, &start(17), SESSION).unwrap();
    let mut view = to_human(&mut game);
    let before_first = game.replay().log.len();
    view = pass(&mut game, &view);
    let _view = pass(&mut game, &view);
    let expected = game.replay().clone();

    // Case 1: primary `<name>.json` is missing after a mid-rotation crash, `.1.json` is valid,
    // and `.2.json` is an older generation. Rewind falls back to `.1.json` and clears `.1`/`.2`.
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("1000.000000000-17.json");
    let gen1 = dir.path().join("1000.000000000-17.1.json");
    let gen2 = dir.path().join("1000.000000000-17.2.json");
    expected.save(&gen1).unwrap();
    expected.save(&gen2).unwrap();
    let gen1_bytes = std::fs::read(&gen1).unwrap();

    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    let rewound = sessions
        .rewind(
            Some("1000.000000000-17"),
            &Rewind {
                to: RewindTo::Decisions(2),
                reroll: false,
                reshuffle: false,
            },
        )
        .unwrap();
    assert_eq!(rewound.path, save);
    assert_eq!(std::fs::read(&rewound.before).unwrap(), gen1_bytes);
    assert_eq!(
        files(dir.path()),
        ["1000.000000000-17.before-1.json", "1000.000000000-17.json"],
        "stale pre-rewind generations are cleared"
    );
    let cut = ReplayFile::load(&save, &CARDS).unwrap();
    assert_eq!(cut.log[..], expected.log[..before_first]);
    assert!(sessions.resume_save("1000.000000000-17").is_ok());
    sessions.close();

    // Case 2: primary `<name>.json` and `.1.json` are corrupt, `.2.json` is valid.
    let dir2 = tempfile::tempdir().unwrap();
    let save2 = dir2.path().join("1000.000000000-17.json");
    let gen1_corrupt = dir2.path().join("1000.000000000-17.1.json");
    let gen2_valid = dir2.path().join("1000.000000000-17.2.json");
    std::fs::write(&save2, b"{truncated").unwrap();
    std::fs::write(&gen1_corrupt, b"{also truncated").unwrap();
    expected.save(&gen2_valid).unwrap();
    let gen2_bytes = std::fs::read(&gen2_valid).unwrap();

    let sessions2 = Sessions::new(&CARDS, Some(dir2.path().to_owned()), |_| {}).on_calling_thread();
    let rewound2 = sessions2
        .rewind(
            Some("1000.000000000-17"),
            &Rewind {
                to: RewindTo::Decisions(2),
                reroll: false,
                reshuffle: false,
            },
        )
        .unwrap();
    assert_eq!(rewound2.path, save2);
    assert_eq!(std::fs::read(&rewound2.before).unwrap(), gen2_bytes);
    assert_eq!(
        files(dir2.path()),
        ["1000.000000000-17.before-1.json", "1000.000000000-17.json"],
        "corrupt and stale pre-rewind generations are cleared"
    );
    let cut2 = ReplayFile::load(&save2, &CARDS).unwrap();
    assert_eq!(cut2.log[..], expected.log[..before_first]);
}
