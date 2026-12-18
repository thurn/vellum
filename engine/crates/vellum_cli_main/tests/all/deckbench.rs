//! `vellum_cli deckbench`, whose games are child processes: a game that crashes is recorded as
//! crashed and reported, the other games equal the same run on threads, and a run continued
//! does not play the crashed game again.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use vellum_cli::deckbench::{Bench, DeckGame, GOLDFISH, Runner, run};
use vellum_cli::match_log::{Verdict, files};

use super::ladder::CATALOG;

/// The binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_vellum_cli");

const SEED: u64 = 5;
const GAMES: u32 = 3;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "vellum-deckbench-bin-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// `vellum_cli deckbench` of `greedy` on Doomsday against the goldfish, [`GAMES`] games, in
/// `out`.
fn deckbench(out: &Path) -> Command {
    let mut c = Command::new(BIN);
    c.args([
        "deckbench",
        "--deck",
        "legacy-doomsday",
        "--against",
        GOLDFISH,
        "--agents",
        "greedy",
        "--games",
        &GAMES.to_string(),
        "--seed",
        &SEED.to_string(),
        "--out",
    ])
    .arg(out)
    .stdin(Stdio::null())
    .stdout(Stdio::null());
    c
}

/// The records in `out`, by game index.
fn games_in(out: &Path) -> Vec<DeckGame> {
    let mut games: Vec<DeckGame> = files::read(&out.join("games.jsonl")).unwrap();
    games.sort_by_key(|g| g.record.pair);
    games
}

#[test]
fn a_game_that_aborts_twice_at_a_decision_is_recorded_as_crashed() {
    let out = scratch("crash");
    let status = deckbench(&out)
        .env("VELLUM_CRASH_AT", "greedy-game0001:5")
        .status()
        .unwrap();
    assert!(status.success());
    let games = games_in(&out);
    assert_eq!(games.len(), GAMES as usize, "{games:?}");
    let crashed = &games[1].record;
    assert_eq!(
        (crashed.outcome, crashed.crashed_at.map(|d| d.0)),
        (Verdict::Crashed, Some(5)),
        "{crashed:?}"
    );
    let report: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let agent = &report["agents"][0];
    assert_eq!(
        agent["crashed"],
        serde_json::json!({ "greedy-game0001": 5 })
    );
    assert_eq!(agent["games"], GAMES - 1);

    // The other games are the ones the same run plays on threads.
    let threads = scratch("crash-threads");
    let bench = Bench {
        deck: "legacy-doomsday".to_owned(),
        against: GOLDFISH.to_owned(),
        opponent: "pass".to_owned(),
        agents: vec!["greedy".to_owned()],
        games: GAMES,
        seed: SEED,
        work: vellum_cli::ladder::PROXY,
        positions: Vec::new(),
        out: threads.clone(),
        runner: Runner::Threads,
    };
    run(&CATALOG, &bench, |_, _| {}).unwrap();
    let whole = games_in(&threads);
    for i in [0, 2] {
        assert_eq!(games[i], whole[i], "game {i}");
    }

    // Continued without the crash, the run plays nothing again.
    assert!(deckbench(&out).status().unwrap().success());
    assert_eq!(games_in(&out), games);
    let _ = fs::remove_dir_all(&out);
    let _ = fs::remove_dir_all(&threads);
}
