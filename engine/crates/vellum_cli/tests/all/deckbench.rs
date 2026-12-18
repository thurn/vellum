use std::fs;
use std::path::PathBuf;

use vellum_cli::deckbench::{Bench, DeckGame, GOLDFISH, Runner, run};
use vellum_cli::match_log::Verdict;
use vellum_cli::match_log::files;

use crate::common::TEST;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vellum-deckbench-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn bench(agents: &[&str], games: u32, out: PathBuf) -> Bench {
    Bench {
        deck: "legacy-doomsday".to_owned(),
        against: GOLDFISH.to_owned(),
        opponent: "pass".to_owned(),
        agents: agents.iter().map(|a| (*a).to_owned()).collect(),
        games,
        seed: 5,
        work: 1_000_000,
        positions: Vec::new(),
        out,
        runner: Runner::Threads,
    }
}

/// The records by seed (seed + game index): games run in parallel, so the file is in finishing order.
fn records(b: &Bench) -> Vec<DeckGame> {
    let mut games: Vec<DeckGame> = files::read(&b.out.join("games.jsonl")).unwrap();
    games.sort_by_key(|g| g.record.seed);
    games
}

/// `pass` keeps its opening hand and plays no land: every land turn it is offered one is
/// skipped, and its transcript has a keep and no mulligan.
#[test]
fn pass_keeps_its_hand_and_never_plays_a_land() {
    let b = bench(&["pass"], 2, scratch("pass"));
    run(&TEST, &b, |_, _| {}).unwrap();
    for g in records(&b) {
        let [mine, _] = g.record.stats.expect("a finished game records its stats");
        assert!(mine.land_turns > 0, "{g:?}");
        assert_eq!(mine.skipped_land_turns, mine.land_turns, "{g:?}");
        let text = fs::read_to_string(
            b.out
                .join("transcripts")
                .join(format!("{}.txt", g.record.game)),
        )
        .unwrap();
        // A decision line ends in `-> <answer>`.
        let answers: Vec<&str> = text
            .lines()
            .filter_map(|l| l.rsplit_once(" -> ").map(|(_, a)| a))
            .collect();
        assert!(answers.contains(&"keep"), "{text}");
        assert!(
            !answers
                .iter()
                .any(|a| a.contains("mulligan") || a.starts_with("play ") && *a != "play first"),
            "{text}"
        );
    }
}

/// Two games of `greedy` against the goldfish alternate the tested seat, and the report counts
/// what the records hold.
#[test]
fn a_run_alternates_the_tested_seat_and_reports_its_records() {
    let b = bench(&["greedy"], 2, scratch("two"));
    let report = run(&TEST, &b, |_, _| {}).unwrap();
    let games = records(&b);
    assert_eq!(games.len(), 2);
    assert_eq!(
        games.iter().map(|g| g.record.seat).collect::<Vec<_>>(),
        [0, 1]
    );
    assert!(
        games
            .iter()
            .all(|g| g.agent == "greedy" && g.record.seed >= 5)
    );
    let a = &report.agents[0];
    let wins = games
        .iter()
        .filter(|g| g.record.outcome == Verdict::Win)
        .count() as u32;
    assert_eq!((a.games, a.wins), (2, wins));
    assert_eq!(
        a.win_ends.values().sum::<u32>(),
        games
            .iter()
            .filter(|g| g.record.outcome == Verdict::Win && g.record.end.is_some())
            .count() as u32
    );
    assert!(b.out.join("report.json").exists());
}

/// A run stopped after one game and started again with more games plays only the rest.
#[test]
fn a_run_stopped_after_one_game_continues_to_two() {
    let out = scratch("continue");
    run(&TEST, &bench(&["greedy"], 1, out.clone()), |_, _| {}).unwrap();
    let before = records(&bench(&["greedy"], 1, out.clone()));
    assert_eq!(before.len(), 1);
    let b = bench(&["greedy"], 2, out);
    let report = run(&TEST, &b, |_, _| {}).unwrap();
    let after = records(&b);
    assert_eq!(after.len(), 2);
    assert_eq!(after[0], before[0]);
    assert_eq!(report.agents[0].games, 2);
}
