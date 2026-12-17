use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use vellum_cli::anchor_replay::{Held, Searched, Walker};
use vellum_cli::match_log::files::{self};
use vellum_cli::match_log::{GameRecord, Verdict as GameVerdict};
use vellum_cli::tournament::game_seed;
use vellum_engine::{Decision, GameTable, State};
use vellum_search::Settings;

use crate::common::TEST;
use vellum_cli::ladder::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vellum-ladder-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// Counts the decisions a walk visits.
struct Visits(u32);

impl Walker for Visits {
    fn visit<L: Held>(
        &mut self,
        _: &str,
        _: &GameTable,
        _: &State<L>,
        _: &Decision<L>,
        _: u16,
        _: &Searched,
        _: [&str; 2],
    ) {
        self.0 += 1;
    }
}

/// A pair's two games share their seed and swap the seats; every game leaves its log and
/// transcript, and `match.json` the result.
#[test]
fn a_pair_shares_its_seed_and_swaps_seats() {
    let out = scratch("pairs");
    let m = Match {
        challenger: "greedy".to_owned(),
        champion: "random".to_owned(),
        work: PROXY,
        bar: Bar::Stronger,
        cap: 6,
        seed: 11,
        out: out.clone(),
        positions: Vec::new(),
        runner: Runner::Threads,
    };
    let r = run(&TEST, &m, |_, _, _| {}).unwrap();
    assert_eq!(
        (r.games, r.pairs.total(), r.verdict),
        (6, 3, Verdict::Undecided)
    );
    assert!(r.wins >= 4, "{r:?}");
    let games: Vec<GameRecord> = files::read(&out.join("games.jsonl")).unwrap();
    assert_eq!(games.len(), 6);
    for pair in 0..3 {
        let mut both: Vec<&GameRecord> = games.iter().filter(|g| g.pair == pair).collect();
        both.sort_by_key(|g| g.seat);
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].seed, both[1].seed);
        assert_eq!(both[0].seed, game_seed(11, 0, pair));
        assert_eq!((both[0].seat, both[1].seat), (0, 1));
        for g in both {
            assert!(out.join("logs").join(format!("{}.jsonl", g.game)).exists());
            assert!(
                out.join("transcripts")
                    .join(format!("{}.txt", g.game))
                    .exists()
            );
        }
    }
    assert!(out.join("match.json").exists());
    // The same seed plays the same games.
    let again = run(
        &TEST,
        &Match {
            out: scratch("again"),
            ..m.clone()
        },
        |_, _, _| {},
    )
    .unwrap();
    assert_eq!(
        (again.wins, again.losses, again.pairs),
        (r.wins, r.losses, r.pairs)
    );
    // Run again, the finished match plays no game and reaches the same result.
    let finished = games_in(&out);
    let rerun = run(&TEST, &m, |_, _, _| {}).unwrap();
    assert_eq!((rerun.wins, rerun.pairs), (r.wins, r.pairs));
    assert_eq!(games_in(&out), finished);
    let _ = fs::remove_dir_all(&out);
    let _ = fs::remove_dir_all(&again.out);
}

/// With positions, four pairs in five start from one, both games from the same, the set
/// cycled through; the fifth starts from the shuffle. The games replay from their records.
#[test]
fn positions_start_four_pairs_in_five() {
    let set = vellum_cli::positions::build(
        &TEST,
        &vellum_cli::positions::Build {
            games: 1,
            seed: 2,
            deck: None,
            settings: Settings {
                family: "pimc2/hidden/rollout/tuned".parse().unwrap(),
                work: 2_000,
                threads: 1,
                miniature: None,
            },
            band: [0.0, 1.0],
        },
        |_| {},
    )
    .unwrap()
    .positions;
    assert!(set.len() >= 2, "{}", set.len());
    let out = scratch("positions");
    let m = Match {
        challenger: "greedy".to_owned(),
        champion: "random".to_owned(),
        work: PROXY,
        bar: Bar::Stronger,
        cap: 12,
        seed: 4,
        out: out.clone(),
        positions: set.clone(),
        runner: Runner::Threads,
    };
    let names: Vec<Option<&str>> = (0..6)
        .map(|p| m.position(p).map(|(n, _)| n.as_str()))
        .collect();
    let name = |k: usize| Some(set[k % set.len()].0.as_str());
    assert_eq!(names, [name(0), name(1), name(2), name(3), None, name(4)]);
    let r = run(&TEST, &m, |_, _, _| {}).unwrap();
    assert_eq!((r.from_positions.total(), r.from_shuffle.total()), (5, 1));
    assert!(r.text().contains("from positions 5"));
    let games: Vec<GameRecord> = files::read(&out.join("games.jsonl")).unwrap();
    for g in &games {
        let expected = m.position(g.pair).map(|(n, _)| n.clone());
        assert_eq!(g.position, expected, "{}", g.game);
        // A shuffle pair plays the decks of a position of the set, never a pairing of its own.
        let decks = g.decks.clone().unwrap();
        assert!(
            set.iter().any(|(_, p)| p.decks == decks),
            "{}: {decks:?}",
            g.game
        );
    }
    assert_eq!(m.shuffle_decks(4), Some(&set[0].1.decks));
    assert_eq!(
        (m.shuffle_decks(3), m.shuffle_decks(9)),
        (None, Some(&set[1 % set.len()].1.decks))
    );
    let mut visited = Visits(0);
    let walked = vellum_cli::anchor_replay::walk(&TEST, &out, "greedy", &mut visited);
    assert_eq!(walked.unwrap(), 12);
    let _ = fs::remove_dir_all(&out);
}

/// A pair with the 61-card Lands deck (`legacy-lands`), the one test deck of more than 60
/// cards: both of its games finish, their records name the decks, and every reader of saved
/// games steps them.
#[test]
fn a_pair_with_the_lands_deck_plays_and_its_records_read_back() {
    use vellum_cards::decks::test_pairing_keys;
    let seed = (0..10_000)
        .find(|&s| test_pairing_keys(game_seed(s, 0, 0)).contains(&"legacy-lands"))
        .unwrap();
    let out = scratch("large");
    let m = Match {
        challenger: "greedy".to_owned(),
        champion: "random".to_owned(),
        work: PROXY,
        bar: Bar::Stronger,
        cap: 2,
        seed,
        out: out.clone(),
        positions: Vec::new(),
        runner: Runner::Threads,
    };
    let r = run(&TEST, &m, |_, _, _| {}).unwrap();
    assert_eq!(r.games, 2, "{r:?}");
    let games: Vec<GameRecord> = files::read(&out.join("games.jsonl")).unwrap();
    assert_eq!(games.len(), 2);
    for g in &games {
        let decks = g.decks.as_ref().expect("a ladder game names its decks");
        assert!(decks.iter().any(|k| k == "legacy-lands"), "{decks:?}");
        assert!(g.decisions > 0 && g.crashed_at.is_none(), "{g:?}");
    }
    // The readers of saved games step them too.
    let walked = vellum_cli::anchor_replay::walk(&TEST, &out, "greedy", &mut Visits(0));
    assert_eq!(walked.unwrap(), 2);
    for g in vellum_cli::anchor_replay::games(&out).unwrap() {
        let t = vellum_cli::game::saved_table(&TEST, &out.join("games.jsonl"), g.decks.as_ref())
            .unwrap();
        vellum_cli::anchor_replay::fits(&out, &t, &g).unwrap();
    }
    let build = vellum_cli::screen::builder("greedy").unwrap();
    let screened = vellum_cli::screen::screen(&TEST, &out, "random", build.as_ref(), None).unwrap();
    assert_eq!(screened.games, 2);
    let _ = fs::remove_dir_all(&out);
}

/// A match of `challenger` against `champion` to `cap` games in `out`.
fn small(challenger: &str, champion: &str, cap: u32, out: PathBuf) -> Match {
    Match {
        challenger: challenger.to_owned(),
        champion: champion.to_owned(),
        work: PROXY,
        bar: Bar::Stronger,
        cap,
        seed: 5,
        out,
        positions: Vec::new(),
        runner: Runner::Threads,
    }
}

/// The matchups a continued match is tested with: fixed agents, a search whose trees carry
/// from one decision to the next, and the adaptive opponent against the original one's family
/// at the same work, the paired comparison `docs/ai-plan.md` describes. The adaptive entrant
/// keeps a turn's credit from one decision to the next, so a resumed game must rebuild it.
fn matchups() -> [(String, String); 3] {
    [
        ("greedy".to_owned(), "greedy+hold".to_owned()),
        (
            "pimc2/hidden/rollout/tuned@300".to_owned(),
            "pimc2/hidden/rollout/tuned@300".to_owned(),
        ),
        (
            "adaptive-v1@300".to_owned(),
            format!("{}@300", vellum_search::APP_OPPONENT),
        ),
    ]
}

/// The lines of `games.jsonl` in `out`, as a set: games finish in any order.
fn games_in(out: &Path) -> BTreeSet<String> {
    fs::read_to_string(out.join("games.jsonl"))
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// `match.json` in `out`, without what names the directory or the day.
fn result_in(out: &Path) -> serde_json::Value {
    let text = fs::read_to_string(out.join("match.json")).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let fields = json.as_object_mut().unwrap();
    fields.remove("out");
    fields.remove("date");
    json
}

/// A match played to cap 2 and run again at cap 4 is the match played to cap 4 at once.
#[test]
fn a_match_extended_to_a_higher_cap_equals_one_played_at_once() {
    for (i, (challenger, champion)) in matchups().iter().enumerate() {
        let whole = small(challenger, champion, 4, scratch(&format!("whole{i}")));
        run(&TEST, &whole, |_, _, _| {}).unwrap();
        let part = small(challenger, champion, 2, scratch(&format!("part{i}")));
        let first = run(&TEST, &part, |_, _, _| {}).unwrap();
        assert_eq!(first.games, 2, "{challenger}");
        run(
            &TEST,
            &Match {
                cap: 4,
                ..part.clone()
            },
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(games_in(&part.out), games_in(&whole.out), "{challenger}");
        assert_eq!(result_in(&part.out), result_in(&whole.out), "{challenger}");
        let _ = fs::remove_dir_all(&whole.out);
        let _ = fs::remove_dir_all(&part.out);
    }
}

/// The lines of `file` in `out`, sorted.
fn lines_in(out: &Path, file: &str) -> Vec<String> {
    let mut lines: Vec<String> = fs::read_to_string(out.join(file))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    lines.sort();
    lines
}

/// Drops the lines of game `game` from `file` in `out`.
fn drop_game(out: &Path, file: &str, game: &str) {
    let path = out.join(file);
    let mut kept = String::new();
    for line in fs::read_to_string(&path).unwrap().lines() {
        if !line.contains(&format!("\"game\":\"{game}\"")) {
            kept += line;
            kept.push('\n');
        }
    }
    fs::write(&path, kept).unwrap();
}

/// A game cut off halfway, its log holding the first half of its decisions and
/// `games.jsonl` no line for it, continues from its log to the record it first reached. A
/// game stopped after its decisions were written but before its record replays to the same
/// record without writing its decisions twice.
#[test]
fn a_half_logged_game_finishes_to_the_same_record() {
    for (i, (challenger, champion)) in matchups().iter().enumerate() {
        let m = small(challenger, champion, 2, scratch(&format!("half{i}")));
        run(&TEST, &m, |_, _, _| {}).unwrap();
        let finished = games_in(&m.out);
        let decisions = lines_in(&m.out, "decisions.jsonl");
        let (whole, half) = ("pair0000-seat0", "pair0000-seat1");
        let log = m.out.join("logs").join(format!("{half}.jsonl"));
        let lines: Vec<String> = fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        assert!(lines.len() > 10, "{challenger}: {} decisions", lines.len());
        fs::write(&log, lines[..lines.len() / 2].join("\n") + "\n").unwrap();
        drop_game(&m.out, "decisions.jsonl", half);
        drop_game(&m.out, "games.jsonl", half);
        // The other game had its decisions written, and then the run stopped.
        drop_game(&m.out, "games.jsonl", whole);
        let left = files::read::<GameRecord>(&m.out.join("games.jsonl"));
        assert!(left.unwrap().is_empty());
        run(&TEST, &m, |_, _, _| {}).unwrap();
        assert_eq!(games_in(&m.out), finished, "{challenger}");
        assert_eq!(
            lines_in(&m.out, "decisions.jsonl"),
            decisions,
            "{challenger}"
        );
        let logged = fs::read_to_string(&log).unwrap().lines().count();
        assert_eq!(logged, lines.len(), "{challenger}");
        let _ = fs::remove_dir_all(&m.out);
    }
}

/// A directory holding another match is refused, naming the field that differs.
#[test]
fn another_challenger_is_refused_by_name() {
    let out = scratch("other");
    run(
        &TEST,
        &small("greedy", "random", 2, out.clone()),
        |_, _, _| {},
    )
    .unwrap();
    let e = run(
        &TEST,
        &small("greedy+hold", "random", 2, out.clone()),
        |_, _, _| {},
    )
    .unwrap_err();
    assert!(
        e.contains("challenger is \"greedy\", not \"greedy+hold\""),
        "{e}"
    );
    let _ = fs::remove_dir_all(&out);
}

/// A match whose sequential test has decided plays no more games when run again, at any
/// cap.
#[test]
fn a_decided_match_plays_nothing_when_run_again() {
    let out = scratch("decided");
    let m = small("greedy", "random", 2, out.clone());
    run(&TEST, &m, |_, _, _| {}).unwrap();
    // Thirty swept pairs after the first, more than the test needs to pass.
    let first: GameRecord = files::read::<GameRecord>(&out.join("games.jsonl")).unwrap()[0].clone();
    let mut games = files::Log::open(&out.join("games.jsonl")).unwrap();
    for pair in 1..=30 {
        for seat in 0..2 {
            games
                .append(&GameRecord {
                    game: format!("pair{pair:04}-seat{seat}"),
                    pair,
                    seat,
                    outcome: GameVerdict::Win,
                    ..first.clone()
                })
                .unwrap();
        }
    }
    drop(games);
    let before = games_in(&out);
    let r = run(&TEST, &Match { cap: 200, ..m }, |_, _, _| {}).unwrap();
    assert_eq!(r.verdict, Verdict::Pass);
    assert!(r.games <= 62, "{}", r.games);
    assert_eq!(games_in(&out), before);
    assert_eq!(fs::read_dir(out.join("logs")).unwrap().count(), 2);
    let _ = fs::remove_dir_all(&out);
}

/// `positions::main` writes `IGNITE_PROGRESS_FILE` before starting and after each game,
/// including when resuming an interrupted build.
#[test]
#[allow(unsafe_code)]
fn positions_build_reports_progress() {
    struct RestoreEnv(Option<std::ffi::OsString>);
    impl Drop for RestoreEnv {
        fn drop(&mut self) {
            unsafe {
                match &self.0 {
                    Some(prev) => std::env::set_var("IGNITE_PROGRESS_FILE", prev),
                    None => std::env::remove_var("IGNITE_PROGRESS_FILE"),
                }
            }
        }
    }

    let out = scratch("positions-progress");
    let cp = vellum_cli::positions::checkpoint_dir(&out).unwrap();
    let _ = fs::remove_dir_all(&cp);
    let progress = std::env::temp_dir().join(format!(
        "vellum-positions-progress-{}.txt",
        std::process::id()
    ));
    let _ = fs::remove_file(&progress);
    let _guard = RestoreEnv(std::env::var_os("IGNITE_PROGRESS_FILE"));
    unsafe {
        std::env::set_var("IGNITE_PROGRESS_FILE", &progress);
    }

    let args: Vec<String> = [
        "build",
        "--games",
        "1",
        "--work",
        "1k",
        "--out",
        out.to_str().unwrap(),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    vellum_cli::positions::main(&TEST, &args).unwrap();

    let reported = fs::read_to_string(&progress).unwrap();
    assert_eq!(reported, "game 1 of 1 cut\n");
    assert!(
        !cp.exists(),
        "checkpoint directory should be removed on success"
    );

    assert_cli_resume_and_output_safety(&progress);

    let _ = fs::remove_file(&progress);
    let _ = fs::remove_dir_all(&out);
    let _ = fs::remove_dir_all(&cp);
}

fn assert_cli_resume_and_output_safety(progress: &Path) {
    let resumed_out = scratch("positions-progress-resume");
    let resumed_cp = vellum_cli::positions::checkpoint_dir(&resumed_out).unwrap();
    let _ = fs::remove_dir_all(&resumed_cp);
    let b = vellum_cli::positions::Build {
        games: 1,
        seed: 0,
        deck: None,
        settings: Settings {
            family: vellum_search::DEEP_SEARCHER,
            work: 1_000,
            threads: 1,
            miniature: None,
        },
        band: [0.45, 0.55],
    };
    // Save game 0 in the checkpoint without writing --out, as if interrupted before final output.
    vellum_cli::positions::build_with_checkpoint(&TEST, &b, &resumed_cp, false, None, |_| {})
        .unwrap();
    assert!(
        !resumed_out.exists(),
        "checkpointed build must not write --out"
    );

    let no_resume_args: Vec<String> = [
        "build",
        "--games",
        "1",
        "--work",
        "1k",
        "--out",
        resumed_out.to_str().unwrap(),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let e = vellum_cli::positions::main(&TEST, &no_resume_args).unwrap_err();
    assert!(e.contains("--resume"), "{e}");

    let _ = fs::remove_file(progress);
    let mut resume_args = no_resume_args.clone();
    resume_args.push("--resume".to_owned());
    vellum_cli::positions::main(&TEST, &resume_args).unwrap();
    assert_eq!(fs::read_to_string(progress).unwrap(), "game 1 of 1 cut\n");
    assert!(
        !resumed_cp.exists(),
        "checkpoint should be removed after resume"
    );

    fs::write(resumed_out.join("existing.txt"), "keep").unwrap();
    let e = vellum_cli::positions::main(&TEST, &resume_args).unwrap_err();
    assert!(e.contains("is not empty"), "{e}");
    let e = vellum_cli::positions::main(&TEST, &no_resume_args).unwrap_err();
    assert!(e.contains("is not empty"), "{e}");
    assert_eq!(
        fs::read_to_string(resumed_out.join("existing.txt")).unwrap(),
        "keep"
    );

    let _ = fs::remove_dir_all(&resumed_out);
    let _ = fs::remove_dir_all(&resumed_cp);
}

/// An interrupted position build resumed from its checkpoint produces the exact same ordered
/// positions, hash and totals as an uninterrupted run without replaying completed games
/// (including games with zero kept positions).
#[test]
fn positions_build_resume_matches_uninterrupted_without_replaying() {
    let fast_settings = Settings {
        family: "pimc2/hidden/rollout/tuned".parse().unwrap(),
        work: 1_000,
        threads: 1,
        miniature: None,
    };
    let b = vellum_cli::positions::Build {
        games: 3,
        seed: 2,
        deck: None,
        settings: fast_settings,
        band: [0.0, 1.0],
    };
    let uninterrupted = vellum_cli::positions::build(&TEST, &b, |_| {}).unwrap();
    assert!(
        !uninterrupted.positions.is_empty(),
        "expected at least one kept position with [0.0, 1.0] band"
    );

    let cp = scratch("positions-resume-cp");
    let err = vellum_cli::positions::build_with_checkpoint(&TEST, &b, &cp, false, Some(2), |_| {})
        .unwrap_err();
    assert!(err.contains("interrupted after 2 of 3"), "{err}");
    assert!(cp.join("header.json").exists());
    assert!(cp.join("games").join("g0000.json").exists());
    assert!(cp.join("games").join("g0001.json").exists());
    assert!(!cp.join("games").join("g0002.json").exists());

    // Simulate a torn atomic write left by a crash on game 2; resume cleans it up and replays game 2.
    fs::write(cp.join("games").join("g0002.tmp"), "{torn").unwrap();

    let reported = std::sync::Mutex::new(Vec::new());
    let resumed = vellum_cli::positions::build_with_checkpoint(&TEST, &b, &cp, true, None, |d| {
        reported.lock().unwrap().push(d);
    })
    .unwrap();
    assert_eq!(
        resumed.played,
        vec![2],
        "games 0 and 1 must not be replayed"
    );
    assert_eq!(reported.into_inner().unwrap(), vec![3]);
    assert!(!cp.join("games").join("g0002.tmp").exists());
    assert_eq!(resumed.built, uninterrupted);
    assert_eq!(
        vellum_cli::positions::hash(&resumed.built.positions).unwrap(),
        vellum_cli::positions::hash(&uninterrupted.positions).unwrap()
    );

    // An empty game (zero kept positions) is still saved and not replayed on resume.
    let empty_b = vellum_cli::positions::Build {
        games: 2,
        seed: 2,
        deck: None,
        settings: fast_settings,
        band: [0.5, 0.5],
    };
    let uninterrupted_empty = vellum_cli::positions::build(&TEST, &empty_b, |_| {}).unwrap();
    assert!(
        uninterrupted_empty.positions.is_empty(),
        "expected no positions in [0.5, 0.5] band"
    );
    let cp_empty = scratch("positions-resume-empty");
    let err = vellum_cli::positions::build_with_checkpoint(
        &TEST,
        &empty_b,
        &cp_empty,
        false,
        Some(1),
        |_| {},
    )
    .unwrap_err();
    assert!(err.contains("interrupted after 1 of 2"), "{err}");
    assert!(cp_empty.join("games").join("g0000.json").exists());

    let resumed_empty = vellum_cli::positions::build_with_checkpoint(
        &TEST,
        &empty_b,
        &cp_empty,
        true,
        None,
        |_| {},
    )
    .unwrap();
    assert_eq!(
        resumed_empty.played,
        vec![1],
        "empty game 0 must not be replayed"
    );
    assert_eq!(resumed_empty.built, uninterrupted_empty);

    let _ = fs::remove_dir_all(&cp);
    let _ = fs::remove_dir_all(&cp_empty);
}

/// Resuming refuses incompatible build inputs, changed code/format identity, and corrupt or
/// unrelated checkpoint directories.
#[test]
fn positions_build_resume_rejects_incompatible_and_corrupt_checkpoints() {
    let base = vellum_cli::positions::Build {
        games: 2,
        seed: 2,
        deck: None,
        settings: Settings {
            family: "pimc2/hidden/rollout/tuned".parse().unwrap(),
            work: 1_000,
            threads: 1,
            miniature: None,
        },
        band: [0.0, 1.0],
    };
    let cp = scratch("positions-resume-invalid");
    vellum_cli::positions::build_with_checkpoint(&TEST, &base, &cp, false, Some(1), |_| {})
        .unwrap_err();

    let expect_err = |b: &vellum_cli::positions::Build, needle: &str| {
        let e = vellum_cli::positions::build_with_checkpoint(&TEST, b, &cp, true, None, |_| {})
            .unwrap_err();
        assert!(e.contains(needle), "expected {needle:?} in {e:?}");
    };

    expect_err(
        &vellum_cli::positions::Build {
            games: 3,
            ..base.clone()
        },
        "games is 2, not 3",
    );
    expect_err(
        &vellum_cli::positions::Build {
            seed: 9,
            ..base.clone()
        },
        "seed is 2, not 9",
    );
    expect_err(
        &vellum_cli::positions::Build {
            deck: Some("legacy-lands".to_owned()),
            ..base.clone()
        },
        "deck is None",
    );
    expect_err(
        &vellum_cli::positions::Build {
            settings: Settings {
                work: 2_000,
                ..base.settings
            },
            ..base.clone()
        },
        "settings are",
    );
    expect_err(
        &vellum_cli::positions::Build {
            band: [0.45, 0.55],
            ..base.clone()
        },
        "band is",
    );

    let header_path = cp.join("header.json");
    let orig_header = fs::read_to_string(&header_path).unwrap();
    let mut header_val: serde_json::Value = serde_json::from_str(&orig_header).unwrap();
    header_val["code"] = serde_json::Value::String("other-binary".to_owned());
    fs::write(
        &header_path,
        serde_json::to_string_pretty(&header_val).unwrap(),
    )
    .unwrap();
    expect_err(&base, "code differs");

    header_val = serde_json::from_str(&orig_header).unwrap();
    header_val["format"] = serde_json::Value::from(99);
    fs::write(
        &header_path,
        serde_json::to_string_pretty(&header_val).unwrap(),
    )
    .unwrap();
    expect_err(&base, "format is 99");

    fs::write(&header_path, "{not valid json").unwrap();
    expect_err(&base, "corrupt checkpoint header");

    fs::remove_file(&header_path).unwrap();
    expect_err(&base, "no header.json");

    fs::write(&header_path, &orig_header).unwrap();
    let game0_path = cp.join("games").join("g0000.json");
    let orig_game0 = fs::read_to_string(&game0_path).unwrap();

    fs::write(&game0_path, "{corrupt").unwrap();
    expect_err(&base, "corrupt game checkpoint");

    let mut game0_val: serde_json::Value = serde_json::from_str(&orig_game0).unwrap();
    game0_val["game"] = serde_json::Value::from(1);
    fs::write(
        &game0_path,
        serde_json::to_string_pretty(&game0_val).unwrap(),
    )
    .unwrap();
    expect_err(&base, "record is for game 1, not 0");

    fs::write(&game0_path, &orig_game0).unwrap();
    fs::write(cp.join("unrelated.txt"), "hi").unwrap();
    expect_err(&base, "unexpected entry");

    let _ = fs::remove_dir_all(&cp);
}

/// A pair on the Doomsday deck (`legacy-doomsday`) records how each game ended and each side's
/// land turns, pile spells and prover counts, the report prints them, and a record written
/// before the ladder kept them still reads.
#[test]
fn a_doomsday_pair_records_its_stats_and_the_report_prints_them() {
    use vellum_cards::decks::test_pairing_keys;
    let seed = (0..10_000)
        .find(|&s| test_pairing_keys(game_seed(s, 0, 0)).contains(&"legacy-doomsday"))
        .unwrap();
    let out = scratch("stats");
    let m = Match {
        seed,
        ..small("greedy", "random", 2, out.clone())
    };
    let r = run(&TEST, &m, |_, _, _| {}).unwrap();
    let games: Vec<GameRecord> = files::read(&out.join("games.jsonl")).unwrap();
    assert_eq!(games.len(), 2);
    for g in &games {
        let [a, b] = g.stats.expect("a finished game records its stats");
        assert!(a.land_turns > 0 && b.land_turns > 0, "{g:?}");
        assert!(a.skipped_land_turns <= a.land_turns);
        assert!(b.skipped_land_turns <= b.land_turns);
        // Neither fixed agent has a prover.
        assert_eq!((a.prover, b.prover), (None, None));
        if g.outcome != GameVerdict::Draw && g.outcome != GameVerdict::Stalled {
            assert!(g.end.is_some(), "{g:?}");
        }
    }
    assert_eq!(r.sides[0].games, 2);
    let text = r.text();
    for part in ["won by damage", "land turns", "pile-spell games"] {
        assert!(text.contains(part), "{part:?} is not in\n{text}");
    }
    // A line from before the fields were kept has neither.
    let mut line: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&games[0]).unwrap()).unwrap();
    let kept = line.as_object_mut().unwrap();
    kept.remove("end");
    kept.remove("stats");
    let old: GameRecord = serde_json::from_value(line).unwrap();
    assert_eq!((old.end, old.stats), (None, None));
    let _ = fs::remove_dir_all(&out);
}
