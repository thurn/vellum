//! Resuming at launch from a replay folder that holds saved games which cannot be restored:
//! they are moved aside, never deleted, and the next older unfinished game is resumed.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use vellum_cards::CARDS;
use vellum_cards::names::ISLAND;
use vellum_session::replay::{Entry, FORMAT_VERSION};
use vellum_session::{
    Format, PlayerView, ReplayFile, Resumed, Seat, Sessions, StartGame, Status, StopsSetting,
    check_resume, fault, newest_save,
};

use crate::sessions::{answer, only_replay, start, to_decision};

/// The text of a saved game that ended, and of one stopped at the human's decision, with the
/// view it stopped at.
fn saved_games() -> (String, String, PlayerView) {
    let dir = tempfile::tempdir().unwrap();
    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), move |u| {
        sent.send(u).unwrap();
    });
    let session = sessions
        .start_game(&start(4, StopsSetting::SMART), None)
        .unwrap();
    let view = to_decision(&views);
    answer(&sessions, &views, view, 3);
    sessions.concede(session).unwrap();
    assert!(matches!(to_decision(&views).status, Status::Over { .. }));
    sessions.close();
    let over = std::fs::read_to_string(only_replay(dir.path())).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), move |u| {
        sent.send(u).unwrap();
    });
    sessions
        .start_game(&start(3, StopsSetting::EXACT), None)
        .unwrap();
    let view = to_decision(&views);
    let stopped = answer(&sessions, &views, view, 5).pop().unwrap();
    // The app quits at the human's decision.
    sessions.close();
    let unfinished = std::fs::read_to_string(only_replay(dir.path())).unwrap();
    (over, unfinished, stopped)
}

/// Every file under `dir`, by its path relative to `dir`, sorted.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![dir.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                found.push(path.strip_prefix(dir).unwrap().to_owned());
            }
        }
    }
    found.sort();
    found
}

#[test]
fn unreadable_saves_are_moved_aside_and_an_older_unfinished_game_resumes() {
    let (over, unfinished, stopped) = saved_games();
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    // From oldest to newest.
    std::fs::write(dir.join("1000-1.json"), &over).unwrap();
    std::fs::write(dir.join("2000-2.json"), &unfinished).unwrap();
    std::fs::write(dir.join("3000-3.json"), &unfinished[..unfinished.len() / 2]).unwrap();
    std::fs::write(dir.join("4000-4.json"), &unfinished).unwrap();
    std::fs::create_dir(dir.join("unreadable")).unwrap();
    std::fs::write(
        dir.join("unreadable/4000-4.json"),
        b"an earlier unreadable save",
    )
    .unwrap();
    let version = format!("\"formatVersion\":{FORMAT_VERSION}");
    assert!(unfinished.contains(&version), "{version}");
    let newer = format!("\"formatVersion\":{}", FORMAT_VERSION + 1);
    let newer_file = unfinished.replace(&version, &newer);
    std::fs::write(dir.join("5000-5.json"), &newer_file).unwrap();
    fault::panic_on_replay(&dir.join("4000-4.json"));

    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), move |u| sent.send(u).unwrap());
    let resumed = sessions.resume_latest();
    assert!(resumed.session.is_some(), "{resumed:?}");
    assert_eq!(resumed.moved_aside, 2);
    assert_eq!(
        to_decision(&views),
        stopped,
        "the older unfinished game resumes"
    );
    sessions.close();
    assert_eq!(
        files(dir),
        [
            ".resumes",
            "1000-1.json",
            "2000-2.json",
            "5000-5.json",
            "unreadable/3000-3.json",
            "unreadable/4000-4.json",
            "unreadable/4000-4.json.1",
        ]
        .map(PathBuf::from),
        "the truncated and panicking files are moved aside, the newer one left, none deleted"
    );
    // An older build refuses a save a newer one wrote and leaves it as it was, so that the
    // game resumes once a build that reads its format runs again.
    assert_eq!(
        std::fs::read_to_string(dir.join("5000-5.json")).unwrap(),
        newer_file,
        "the newer save's bytes are unchanged"
    );
    assert_eq!(
        std::fs::read(dir.join("unreadable/4000-4.json")).unwrap(),
        b"an earlier unreadable save"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("unreadable/4000-4.json.1")).unwrap(),
        unfinished
    );
}

#[test]
fn a_panic_starting_a_resumed_game_leaves_other_saves_resumable() {
    let (_, unfinished, stopped) = saved_games();
    let dir = tempfile::tempdir().unwrap();
    let older = dir.path().join("1000-1.json");
    let newer = dir.path().join("2000-2.json");
    std::fs::write(&older, &unfinished).unwrap();
    std::fs::write(&newer, &unfinished).unwrap();
    let (send, views) = channel();
    let panic_for = newer.clone();
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), move |u| {
        send.send(u).unwrap();
    })
    .with_started(move |_, path, _| {
        assert_ne!(
            path,
            Some(panic_for.as_path()),
            "a panic during session startup"
        );
    });

    let resumed = sessions.resume_latest();
    assert!(resumed.session.is_some());
    assert_eq!(resumed.moved_aside, 1);
    let view = to_decision(&views);
    let (Status::Deciding { decision }, Status::Deciding { decision: saved }) =
        (view.status, stopped.status)
    else {
        panic!("the older game should resume at its saved decision");
    };
    assert_eq!(decision.id.seq, saved.id.seq);
    assert_eq!(decision.candidates, saved.candidates);
    sessions.close();
    assert_eq!(
        std::fs::read_to_string(dir.path().join("unreadable/2000-2.json")).unwrap(),
        unfinished
    );
    assert!(!newer.exists());
}

#[test]
fn a_finished_newest_game_stops_the_search() {
    let (over, unfinished, _) = saved_games();
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    std::fs::write(dir.join("1000-1.json"), &unfinished).unwrap();
    std::fs::write(dir.join("2000-2.json"), &over).unwrap();
    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), |_| {});
    assert_eq!(sessions.resume_latest(), Resumed::default());
    assert_eq!(sessions.current(), None);
    sessions.close();
    assert_eq!(
        files(dir),
        ["1000-1.json", "2000-2.json"].map(PathBuf::from),
        "nothing is moved"
    );
}

/// A finished game's save says that it ended, and a launch never resumes a save that says so.
/// A newer build can replay an old save differently: the replay then parts from the record
/// and the game is rebuilt from the latest turn's beginning, where it is not over yet. The
/// app once found such a finished game unfinished and offered Continue on the main menu.
#[test]
fn a_save_that_says_its_game_ended_is_never_resumed_whatever_its_log_replays_to() {
    let (over, unfinished, _) = saved_games();
    let over: ReplayFile = serde_json::from_str(&over).unwrap();
    assert!(over.ended, "a game that ended says so in its save");
    let mut unfinished: ReplayFile = serde_json::from_str(&unfinished).unwrap();
    assert!(!unfinished.ended, "an unfinished game's save does not");

    // The unfinished log stands for a finished game whose replay stops short of its end.
    unfinished.ended = true;
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    std::fs::write(
        dir.join("1000-1.json"),
        serde_json::to_vec(&unfinished).unwrap(),
    )
    .unwrap();
    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), |_| {});
    assert_eq!(sessions.find_latest(), Resumed::default(), "no Continue");
    assert_eq!(sessions.resume_latest(), Resumed::default());
    assert_eq!(sessions.current(), None);
    sessions.close();
    assert_eq!(
        files(dir),
        [PathBuf::from("1000-1.json")],
        "nothing is moved"
    );
}

#[test]
fn dropping_sessions_before_the_resumed_view_leaves_the_save_untouched() {
    const HANG: Duration = Duration::from_secs(120);
    let (_, mut unfinished, _) = saved_games();
    // Keep the save valid but distinguish it from the game thread's reserialization.
    unfinished.push('\n');
    let dir = tempfile::tempdir().unwrap();
    let replay = dir.path().join("1000-1.json");
    std::fs::write(&replay, &unfinished).unwrap();

    let (release, released) = channel();
    fault::before_next_game_plays(move || released.recv_timeout(HANG).unwrap());
    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), move |u| {
        sent.send(u).unwrap();
    });
    assert!(sessions.resume_latest().session.is_some());
    drop(sessions);
    release.send(()).unwrap();

    // The game drops its writer before the callback. A disconnected channel means the
    // writer has stopped and the detached game sent no view.
    assert_eq!(
        views.recv_timeout(HANG),
        Err(RecvTimeoutError::Disconnected)
    );
    assert!(
        std::fs::read_to_string(replay).unwrap() == unfinished,
        "the detached game rewrote the replay after Sessions was dropped"
    );
}

#[test]
fn truncated_replays_and_leftover_partials_never_panic_or_delete_files() {
    let (_, older_good, _) = saved_games();
    let scratch = tempfile::tempdir().unwrap();
    let record_dir = scratch.path().join("record");
    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(record_dir.clone()), move |u| {
        sent.send(u).unwrap();
    });
    sessions
        .start_game(&start(11, StopsSetting::SMART), None)
        .unwrap();
    let view = to_decision(&views);
    answer(&sessions, &views, view, 8);
    drop(sessions);
    let bytes = std::fs::read(only_replay(&record_dir)).unwrap();

    // Every byte length when the file is small; otherwise every 7th byte, every JSON token
    // boundary, and the last 64 bytes.
    let mut lengths: Vec<usize> = if bytes.len() <= 8192 {
        (0..=bytes.len()).collect()
    } else {
        (0..=bytes.len())
            .filter(|&i| {
                i % 7 == 0
                    || i + 64 >= bytes.len()
                    || (i > 0
                        && matches!(
                            bytes[i - 1],
                            b'{' | b'}' | b'[' | b']' | b':' | b',' | b'"' | b' ' | b'\n' | b'\t'
                        ))
            })
            .collect()
    };
    if *lengths.last().unwrap() != bytes.len() {
        lengths.push(bytes.len());
    }

    for len in lengths {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        std::fs::write(dir.join("2000-2.json"), &bytes[..len]).unwrap();

        let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), |_| {}).on_calling_thread();
        let resumed = sessions.resume_latest();
        sessions.close();
        if len < bytes.len() {
            assert_eq!(resumed.session, None, "truncated at {len} bytes");
            assert_eq!(resumed.moved_aside, 1, "truncated at {len} bytes");
            assert_eq!(
                files(dir),
                [PathBuf::from("unreadable/2000-2.json")],
                "truncated at {len} bytes"
            );
        } else {
            assert!(resumed.session.is_some(), "full replay resumes");
            assert_eq!(resumed.moved_aside, 0);
            assert_eq!(files(dir), [".resumes", "2000-2.json"].map(PathBuf::from));
        }
    }

    for prefix in [0, 1, bytes.len() / 2, bytes.len() - 1, bytes.len()] {
        let folder = tempfile::tempdir().unwrap();
        let only_partial = folder.path().join("only-partial");
        std::fs::create_dir_all(&only_partial).unwrap();
        std::fs::write(only_partial.join("2000-2.partial"), &bytes[..prefix]).unwrap();
        let sessions = Sessions::new(&CARDS, Some(only_partial.clone()), |_| {});
        assert_eq!(sessions.resume_latest(), Resumed::default());
        drop(sessions);
        assert_eq!(files(&only_partial), [PathBuf::from("2000-2.partial")]);

        let beside_good = folder.path().join("beside-good");
        std::fs::create_dir_all(&beside_good).unwrap();
        std::fs::write(beside_good.join("1000-1.json"), &older_good).unwrap();
        std::fs::write(beside_good.join("2000-2.partial"), &bytes[..prefix]).unwrap();
        let (sent, views) = channel();
        let sessions = Sessions::new(&CARDS, Some(beside_good.clone()), move |view| {
            sent.send(view).unwrap();
        });
        let resumed = sessions.resume_latest();
        assert!(resumed.session.is_some(), "older good game resumes");
        to_decision(&views);
        sessions.close();
        assert_eq!(resumed.moved_aside, 0);
        assert_eq!(
            files(&beside_good),
            [".resumes", "1000-1.json", "2000-2.partial"].map(PathBuf::from)
        );
    }
}

/// A human who leaves a game of four, by conceding or by drawing from an empty library, while
/// the agents play on. The save records that they left at once, though they have no decision
/// left to save at, and the next launch resumes nothing: the game is over for the human.
/// Before, the save stayed at the human's last decision, so every launch put them back into a
/// game they had left.
#[test]
fn a_game_of_four_the_human_left_is_saved_and_never_resumed() {
    for concede in [true, false] {
        // The agents' libraries are long enough that they still play when the save is read.
        let human = if concede { 200 } else { 8 };
        let start = StartGame {
            seed: 1,
            format: Format::CONSTRUCTED,
            decks: [human, 200, 200, 200]
                .map(|n| vec![(n, ISLAND.to_owned())])
                .to_vec(),
            humans: vec![Seat::P0],
            agents: StartGame::others(4, &[Seat::P0], "greedy"),
            stops: StopsSetting::SMART,
            sideboards: Vec::new(),
            ante: false,
            supplements: Vec::new(),
        };
        let dir = tempfile::tempdir().unwrap();
        let (sent, views) = channel();
        let sessions = Sessions::new(&CARDS, Some(dir.path().to_owned()), move |u| {
            sent.send(u).unwrap();
        });
        let session = sessions.start_game(&start, None).unwrap();
        let mut view = to_decision(&views);
        if concede {
            sessions.concede(session).unwrap();
        }
        // The save is flushed before the view of the first agent's decision after the human
        // left goes out.
        while view.players.you().left.is_none() || view.status != Status::Thinking {
            // A conceding human's open decision is closed, so only the other one answers.
            if let Status::Deciding { decision } = &view.status
                && !concede
            {
                let index = vellum_session::CandidateIndex(0);
                sessions.choose(decision.id, index).unwrap();
            }
            view = views.recv_timeout(Duration::from_secs(120)).unwrap().view;
        }
        let path = only_replay(dir.path());
        let saved = ReplayFile::load(&path, &CARDS).unwrap();
        assert_eq!(
            saved.log.contains(&Entry::Concede { seat: 0 }),
            concede,
            "the save is the one the human left"
        );
        sessions.close();

        let folder = tempfile::tempdir().unwrap();
        std::fs::copy(&path, folder.path().join("1000-1.json")).unwrap();
        let sessions = Sessions::new(&CARDS, Some(folder.path().to_owned()), |_| {});
        assert_eq!(
            sessions.resume_latest(),
            Resumed::default(),
            "a game the human left is not resumed, nor moved aside (conceded: {concede})"
        );
        sessions.close();
        assert_eq!(files(folder.path()), [PathBuf::from("1000-1.json")]);
    }
}

/// Launch after launch resumes an unfinished game, until three in a row have resumed it at the
/// same point with nobody playing on: the next launch moves it aside rather than resume it
/// again, so that a save that can never move on, as a concession the session once failed to
/// save could not, never traps the player in its game. A decision answered in between
/// starts the count again.
#[test]
fn a_save_resumed_three_launches_in_a_row_at_one_point_is_moved_aside() {
    let (_, unfinished, _) = saved_games();
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    std::fs::write(dir.join("1000-1.json"), &unfinished).unwrap();
    // Launches the app, which resumes what it can, and answers `answers` decisions before
    // quitting.
    let launch = |answers: usize| {
        let (sent, views) = channel();
        let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), move |u| {
            sent.send(u).unwrap();
        });
        let resumed = sessions.resume_latest();
        if resumed.session.is_some() && answers > 0 {
            let view = to_decision(&views);
            answer(&sessions, &views, view, answers);
        }
        sessions.close();
        resumed
    };
    let resumes = |r: Resumed| r.session.is_some() && r.moved_aside == 0;
    assert!(resumes(launch(0)) && resumes(launch(0)));
    // The third launch answers a decision, so it and the three after it resume.
    assert!(resumes(launch(1)));
    for i in 0..3 {
        assert!(resumes(launch(0)), "launch {i} after the answer resumes");
    }
    assert_eq!(
        launch(0),
        Resumed {
            session: None,
            unfinished: false,
            moved_aside: 2
        },
        "the fourth launch at the same point moves the save and its backup generation aside"
    );
    assert_eq!(
        files(dir),
        [
            ".resumes",
            "unreadable/1000-1.1.json",
            "unreadable/1000-1.json",
        ]
        .map(PathBuf::from)
    );
}

#[test]
fn torn_newest_generation_resumes_from_previous_generation() {
    let (_, unfinished, stopped) = saved_games();
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    std::fs::write(dir.join("2000-2.json"), &unfinished[..unfinished.len() / 2]).unwrap();
    std::fs::write(dir.join("2000-2.1.json"), &unfinished).unwrap();

    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), move |u| {
        sent.send(u).unwrap();
    });
    let resumed = sessions.resume_latest();
    assert!(resumed.session.is_some(), "{resumed:?}");
    assert_eq!(resumed.moved_aside, 1);
    assert_eq!(
        to_decision(&views),
        stopped,
        "resumes from `.1.json` when the newest file is truncated"
    );
    sessions.close();
    assert_eq!(
        files(dir),
        [
            ".resumes",
            "2000-2.1.json",
            "2000-2.json",
            "unreadable/2000-2.json",
        ]
        .map(PathBuf::from),
        "the torn newest generation moved to unreadable/, `.1.json` stayed intact, and the resumed game restored `2000-2.json`"
    );
}

#[test]
fn panic_on_replay_falls_back_through_generations_for_latest_and_named_save() {
    let (_, unfinished, stopped) = saved_games();

    // `resume_latest` falls back from `.json` to `.1.json` when `.json` panics on replay.
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    std::fs::write(dir.join("2000-2.json"), &unfinished).unwrap();
    std::fs::write(dir.join("2000-2.1.json"), &unfinished).unwrap();
    fault::panic_on_replay(&dir.join("2000-2.json"));

    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), move |u| {
        sent.send(u).unwrap();
    });
    let resumed = sessions.resume_latest();
    assert!(resumed.session.is_some(), "{resumed:?}");
    assert_eq!(resumed.moved_aside, 1);
    assert_eq!(to_decision(&views), stopped);
    sessions.close();
    assert_eq!(
        files(dir),
        [
            ".resumes",
            "2000-2.1.json",
            "2000-2.json",
            "unreadable/2000-2.json",
        ]
        .map(PathBuf::from)
    );

    // `resume_save` also falls back through generations (`.json` panics, `.1.json` truncated ->
    // resumes `.2.json`) and moves both bad generations to `unreadable/`.
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    std::fs::write(dir.join("3000-3.json"), &unfinished).unwrap();
    std::fs::write(
        dir.join("3000-3.1.json"),
        &unfinished[..unfinished.len() / 2],
    )
    .unwrap();
    std::fs::write(dir.join("3000-3.2.json"), &unfinished).unwrap();
    fault::panic_on_replay(&dir.join("3000-3.json"));

    let (sent, views) = channel();
    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), move |u| {
        sent.send(u).unwrap();
    });
    let resumed = sessions.resume_save("3000-3").unwrap();
    assert!(resumed.session.is_some(), "{resumed:?}");
    assert_eq!(resumed.moved_aside, 2);
    assert_eq!(to_decision(&views), stopped);
    sessions.close();
    assert_eq!(
        files(dir),
        [
            "3000-3.2.json",
            "3000-3.json",
            "unreadable/3000-3.1.json",
            "unreadable/3000-3.json",
        ]
        .map(PathBuf::from)
    );
}

#[test]
fn saves_lists_turn_decisions_edited_flag_and_rolling_generations() {
    let (_, unfinished, _) = saved_games();
    let parsed: ReplayFile = serde_json::from_str(&unfinished).unwrap();
    let expected_decisions = parsed.log.len();
    let expected_turn = parsed
        .log
        .iter()
        .rev()
        .find_map(|entry| match entry {
            Entry::Checkpoint(cp) => Some(cp.turn),
            _ => None,
        })
        .or_else(|| parsed.from.as_ref().map(|cp| cp.turn));

    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    // Newer save: torn gen 0, valid edited gen 1, valid gen 2.
    let mut edited_value: serde_json::Value = serde_json::from_str(&unfinished).unwrap();
    edited_value["edited"] = serde_json::Value::Bool(true);
    let edited_text = serde_json::to_string(&edited_value).unwrap();
    std::fs::write(dir.join("2000-2.json"), &unfinished[..unfinished.len() / 2]).unwrap();
    std::fs::write(dir.join("2000-2.1.json"), &edited_text).unwrap();
    std::fs::write(dir.join("2000-2.2.json"), &unfinished).unwrap();

    // Older save: single unedited generation.
    std::fs::write(dir.join("1000-1.json"), &unfinished).unwrap();
    // Non-save files are ignored.
    std::fs::write(dir.join("3000-3.partial"), b"{}").unwrap();
    std::fs::write(dir.join(".resumes"), b"{}").unwrap();

    let sessions = Sessions::new(&CARDS, Some(dir.to_owned()), |_| {});
    let listed = sessions.saves();
    assert_eq!(listed.len(), 2, "{listed:?}");

    assert_eq!(listed[0].name, "2000-2");
    assert_eq!(listed[0].path, dir.join("2000-2.json"));
    assert_eq!(listed[0].turn, expected_turn);
    assert_eq!(listed[0].decisions, Some(expected_decisions));
    assert!(listed[0].edited);
    assert_eq!(
        listed[0]
            .generations
            .iter()
            .map(|g| (g.index, g.path.clone()))
            .collect::<Vec<_>>(),
        vec![
            (0, dir.join("2000-2.json")),
            (1, dir.join("2000-2.1.json")),
            (2, dir.join("2000-2.2.json")),
        ]
    );

    assert_eq!(listed[1].name, "1000-1");
    assert_eq!(listed[1].turn, expected_turn);
    assert_eq!(listed[1].decisions, Some(expected_decisions));
    assert!(!listed[1].edited);
    assert_eq!(listed[1].generations.len(), 1);
    assert_eq!(listed[1].generations[0].index, 0);
}

#[test]
fn a_resume_check_passes_only_a_save_this_build_replays_as_played() {
    let (_, unfinished, _) = saved_games();
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    let save = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path
    };
    let played = save("2000-2.json", &unfinished);
    assert_eq!(check_resume(&CARDS, &played), Ok(()));

    let truncated = save("3000-3.json", &unfinished[..unfinished.len() / 2]);
    assert!(check_resume(&CARDS, &truncated).is_err());
    let panicking = save("4000-4.json", &unfinished);
    fault::panic_on_replay(&panicking);
    let panicked = check_resume(&CARDS, &panicking).unwrap_err();
    assert!(panicked.contains("panicked"), "{panicked}");
    // A turn's board that differs from the record would be rebuilt by a resume, which makes
    // the player play part of the turn again, so the check refuses it.
    let life = "\"life\":20";
    assert!(
        unfinished.contains(life),
        "the save records each turn's life"
    );
    let diverged = save("5000-5.json", &unfinished.replacen(life, "\"life\":19", 1));
    assert!(check_resume(&CARDS, &diverged).is_err());

    assert_eq!(newest_save(dir), Some(diverged.clone()));
    assert_eq!(
        std::fs::read_to_string(&played).unwrap(),
        unfinished,
        "the check writes nothing"
    );
    assert_eq!(
        files(dir),
        ["2000-2.json", "3000-3.json", "4000-4.json", "5000-5.json"].map(PathBuf::from),
        "the check moves nothing aside"
    );
}
