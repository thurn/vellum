//! Random games over a named batch of cards, for `just card ingest`'s `fuzz` step: the bar for a
//! supported card includes "fuzz play including the card raises no invariant"
//! (`docs/engine-architecture.md`). A generated scenario plays one card on a small board; only
//! random games show what happens when a batch's cards share a game.
//!
//! `VELLUM_FUZZ_CARDS` names a file of card names, one per line, and `VELLUM_FUZZ_REPORT` the
//! file the test writes, one JSON line per game:
//! `{"pass", "game", "seed", "decks": [[names], [names]], "ok", "failure", "widened", "decisions"}`.
//! A singles game adds `"card"`, the card it plays.
//!
//! - **Pools** (the default). For each pass 0, 1 and 2, the names are ordered by the hash rank
//!   fuzz decks use ([`rank`]), seeded with the pass, and cut into groups of
//!   [`FUZZ_NONBASICS`]. Each group is one deck ([`fuzz_deck_from`]), and deck `2g` plays deck
//!   `2g + 1` with game seed `pass << 32 | g`. A last deck with no partner plays its pass's
//!   deck 0, so every card is in three games. Passes 0 and 1 play both seats with
//!   [`RandomAgent`]; pass 2 plays both with [`GreedyAgent`], the policy rollouts use, which
//!   answers "yes" and takes the first option, and so finds loops uniform play does not.
//! - **Singles** (when `VELLUM_FUZZ_SINGLES` is set, as pass 3). Each card plays 20 games
//!   between two decks of it and basic lands: 10 with `RandomAgent` and 10 with `GreedyAgent`.
//!
//! `VELLUM_FUZZ_ROUND=<n>` plays round `n` (0 if unset): the same passes with other decks and
//! other seeds, so a long run plays new games by counting rounds up.
//!
//! A game fails as one of `games::random_games_keep_the_invariants` does: a panic (a debug
//! assertion of an invariant among them), a reference naming no object, a decision with no
//! candidate, a repeated state, or a stall for any reason but the turn limit. A game that spends
//! its decisions for a turn is played again with a player game's budget, since a large board can
//! need more than a rollout's in one turn: only one that spends that too fails. Each game runs
//! under `catch_unwind`, so one failure does not end the run, and the test itself passes: the
//! report is what the ingest step reads.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use crate::common::widening::{Widened, compares_layouts, play_widening};
use crate::common::{agents, dealt};
use vellum_cards::CARDS;
use vellum_cards::decks::{FUZZ_NONBASICS, fuzz_deck_from, rank};
use vellum_engine::card::{CardDef, Supertypes};
use vellum_engine::{Format, GameTable, Limits, Outcome, StallReason};
use vellum_search::GreedyAgent;

/// The pool passes: two with random agents, then one with greedy ones.
const PASSES: u64 = 3;

/// The pass number a singles game reports.
const SINGLES_PASS: u64 = PASSES;

/// Games each card plays in singles, half with each agent.
const SINGLES_GAMES: u64 = 20;

/// Env var naming the round: see the module comment.
const ROUND_ENV: &str = "VELLUM_FUZZ_ROUND";

/// Env var carrying the explicit worker grant from `card ingest`'s fuzz step.
const WORKERS_ENV: &str = "VELLUM_FUZZ_JOBS";

/// Plays the batch `VELLUM_FUZZ_CARDS` names and writes a line per game to `VELLUM_FUZZ_REPORT`.
#[test]
#[ignore = "plays the batch a file names: `just card ingest`'s fuzz step runs it"]
fn named_cards_keep_the_invariants() {
    let names = std::env::var("VELLUM_FUZZ_CARDS").expect("VELLUM_FUZZ_CARDS names a file");
    let report = std::env::var("VELLUM_FUZZ_REPORT").expect("VELLUM_FUZZ_REPORT names a file");
    let text = std::fs::read_to_string(&names).expect("the card list");
    let cards: Vec<&'static CardDef> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|name| {
            CARDS
                .get(name)
                .unwrap_or_else(|| panic!("{name}: no card file of that name is built"))
        })
        .collect();
    let round = std::env::var(ROUND_ENV).map_or(0, |n| n.parse().expect("a round"));
    let mut jobs = Vec::new();
    for pass in 0..PASSES {
        jobs.extend(pool_pass_jobs(round, pass, &cards));
    }
    if std::env::var_os("VELLUM_FUZZ_SINGLES").is_some() {
        jobs.extend(singles_jobs(round, &cards));
    }
    let workers = worker_limit();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&report).expect("the report"));
    let mut failures = 0;
    let mut games = 0;
    let mut write = |line: Line| {
        games += 1;
        failures += usize::from(line.failure.is_some());
        writeln!(out, "{}", line.json()).expect("a report line");
        out.flush().expect("the report");
    };
    let started = Instant::now();
    run_jobs(&jobs, workers, play_job, |job, line| {
        if let Some(progress) = &job.progress {
            println!("{progress}");
        }
        write(line);
    });
    let elapsed = started.elapsed().as_secs_f64();
    println!(
        "{failures} of {games} games failed in {elapsed:.2}s ({workers} worker(s)); report in {report}"
    );
}

/// One scheduled game in a batch fuzz run.
struct Job {
    pass: u64,
    game: u64,
    seed: u64,
    decks: [Vec<(u8, &'static str)>; 2],
    names: [Vec<&'static str>; 2],
    card: Option<&'static str>,
    greedy: bool,
    progress: Option<String>,
}

/// The worker count from `raw`, falling back to `1` when absent or invalid, and clamped to
/// `available`.
fn parse_worker_limit(raw: Option<&str>, available: usize) -> usize {
    let available = available.max(1);
    raw.and_then(|text| text.trim().parse::<usize>().ok())
        .filter(|&n| n >= 1)
        .map_or(1, |n| n.min(available))
}

fn worker_limit() -> usize {
    let available = std::thread::available_parallelism().map_or(1, usize::from);
    parse_worker_limit(std::env::var(WORKERS_ENV).ok().as_deref(), available)
}

/// Runs `jobs` across at most `workers` scoped threads and commits each [`Line`] in `jobs` order.
fn run_jobs<T: Sync, F>(jobs: &[T], workers: usize, run: F, mut commit: impl FnMut(&T, Line))
where
    F: Fn(&T) -> Line + Sync,
{
    if jobs.is_empty() {
        return;
    }
    let threads = workers.clamp(1, jobs.len());
    if threads == 1 {
        for job in jobs {
            commit(job, run(job));
        }
        return;
    }
    let next = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel::<(usize, Line)>();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let tx = tx.clone();
            let next = &next;
            let run = &run;
            scope.spawn(move || {
                loop {
                    let idx = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(idx) else {
                        break;
                    };
                    let line = run(job);
                    if tx.send((idx, line)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        let mut pending: Vec<Option<Line>> = (0..jobs.len()).map(|_| None).collect();
        let mut next_commit = 0;
        for (idx, line) in rx {
            pending[idx] = Some(line);
            while next_commit < pending.len()
                && let Some(ready) = pending[next_commit].take()
            {
                commit(&jobs[next_commit], ready);
                next_commit += 1;
            }
        }
    });
}

/// Plays one scheduled batch game and fills in its report metadata.
fn play_job(job: &Job) -> Line {
    let mut line = play(
        job.seed,
        [job.decks[0].as_slice(), job.decks[1].as_slice()],
        job.greedy,
    );
    line.pass = job.pass;
    line.game = job.game;
    line.decks.clone_from(&job.names);
    line.card = job.card;
    line
}

/// What orders and seeds the decks of pass `pass` of round `round`: no two passes of any rounds
/// share one, and round 0's is the pass number.
fn salt(round: u64, pass: u64) -> u64 {
    round * (PASSES + 1) + pass
}

/// The games of pool pass `pass` of round `round` over `cards`.
fn pool_pass_jobs(round: u64, pass: u64, cards: &[&'static CardDef]) -> Vec<Job> {
    let salt = salt(round, pass);
    let mut order = cards.to_vec();
    order.sort_unstable_by_key(|c| (rank(salt, c.name), c.name));
    let groups: Vec<&[&'static CardDef]> = order.chunks(FUZZ_NONBASICS).collect();
    let decks: Vec<_> = groups
        .iter()
        .map(|group| fuzz_deck_from(salt, &with_basics(group)))
        .collect();
    let games = decks.len().div_ceil(2);
    (0..games)
        .map(|g| {
            let (a, b) = (
                2 * g,
                if 2 * g + 1 < decks.len() {
                    2 * g + 1
                } else {
                    0
                },
            );
            Job {
                pass,
                game: g as u64,
                seed: salt << 32 | g as u64,
                decks: [decks[a].clone(), decks[b].clone()],
                names: [a, b].map(|d| groups[d].iter().map(|c| c.name).collect()),
                card: None,
                greedy: pass == PASSES - 1,
                progress: Some(format!("pass {pass}, game {} of {games}", g + 1)),
            }
        })
        .collect()
}

/// Round `round`'s singles games over `cards`, half random and half greedy for each card.
fn singles_jobs(round: u64, cards: &[&'static CardDef]) -> Vec<Job> {
    let mut jobs = Vec::with_capacity(cards.len() * usize::try_from(SINGLES_GAMES).unwrap());
    for (i, &card) in cards.iter().enumerate() {
        for j in 0..SINGLES_GAMES {
            let seed = salt(round, SINGLES_PASS) << 32 | (i as u64 * SINGLES_GAMES + j);
            let deck = fuzz_deck_from(seed, &with_basics(&[card]));
            jobs.push(Job {
                pass: SINGLES_PASS,
                game: j,
                seed,
                decks: [deck.clone(), deck],
                names: [vec![card.name], vec![card.name]],
                card: Some(card.name),
                greedy: j >= SINGLES_GAMES / 2,
                progress: None,
            });
        }
    }
    jobs
}

/// `cards` and every basic land, as [`fuzz_deck_from`] takes a pool.
fn with_basics(cards: &[&'static CardDef]) -> Vec<&'static CardDef> {
    CARDS
        .cards()
        .iter()
        .copied()
        .filter(|c| c.front().supertypes.contains(Supertypes::BASIC))
        .chain(cards.iter().copied())
        .collect()
}

/// One game's line of the report.
#[derive(Default)]
struct Line {
    pass: u64,
    game: u64,
    seed: u64,
    decks: [Vec<&'static str>; 2],
    card: Option<&'static str>,
    failure: Option<String>,
    widened: Option<&'static str>,
    decisions: Option<u32>,
}

impl Line {
    fn json(&self) -> String {
        let names = |deck: &[&str]| {
            let quoted: Vec<String> = deck.iter().map(|n| quote(n)).collect();
            format!("[{}]", quoted.join(", "))
        };
        let mut s = format!(
            "{{\"pass\": {}, \"game\": {}, \"seed\": {}, \"decks\": [{}, {}], \"ok\": {}, \
             \"failure\": {}, \"widened\": [{}], \"decisions\": {}",
            self.pass,
            self.game,
            self.seed,
            names(&self.decks[0]),
            names(&self.decks[1]),
            self.failure.is_none(),
            self.failure.as_deref().map_or("null".to_owned(), quote),
            self.widened.map_or(String::new(), quote),
            self.decisions.map_or("null".to_owned(), |n| n.to_string()),
        );
        if let Some(card) = self.card {
            let _ = write!(s, ", \"card\": {}", quote(card));
        }
        s.push('}');
        s
    }
}

/// `text` as a JSON string.
fn quote(text: &str) -> String {
    let mut s = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", u32::from(c));
            }
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// Plays game `seed` between `decks`, with greedy agents or random ones, and says how it went.
/// The failure is the first line of what failed it.
fn play(seed: u64, decks: [&[(u8, &'static str)]; 2], greedy: bool) -> Line {
    let line = play_with_budget(seed, decks, greedy, Limits::DEFAULT.decisions_per_turn);
    if line
        .failure
        .as_deref()
        .is_some_and(|f| f.contains(OVER_BUDGET))
    {
        return play_with_budget(seed, decks, greedy, Limits::PLAYER.decisions_per_turn);
    }
    line
}

/// What a failure says of a game that spent its decisions for a turn.
const OVER_BUDGET: &str = "stalled on DecisionsPerTurn";

/// [`play`] with `decisions_per_turn` decisions in each turn.
fn play_with_budget(
    seed: u64,
    decks: [&[(u8, &'static str)]; 2],
    greedy: bool,
    decisions_per_turn: u16,
) -> Line {
    let played = catch_unwind(AssertUnwindSafe(|| -> Widened {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).expect("a legal table");
        let (t, mut s) = dealt(t, seed);
        let mut profile = s.profile();
        profile.limits.decisions_per_turn = decisions_per_turn;
        s.set_profile(profile);
        let mut kinds = HashMap::new();
        let compare = compares_layouts(seed);
        if greedy {
            let mut greedy = [GreedyAgent::new(&t), GreedyAgent::new(&t)];
            play_widening(&t, s, seed, &mut kinds, compare, &mut greedy)
        } else {
            play_widening(&t, s, seed, &mut kinds, compare, &mut agents(seed))
        }
    }));
    let mut line = Line {
        seed,
        ..Line::default()
    };
    match played {
        Ok(w) => {
            line.widened = w.filled;
            line.decisions = Some(w.decisions);
            if let Outcome::Stalled(reason) = w.outcome
                && !matches!(reason, StallReason::Turns)
            {
                line.failure = Some(format!("stalled on {reason:?} ({:?})", w.ran_out));
            }
        }
        Err(panic) => {
            let text = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("a panic with no message");
            line.failure = Some(text.lines().next().unwrap_or_default().to_owned());
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Condvar, Mutex};

    /// Greedy players of Sun Warriors end a long game with hundreds of red mana from
    /// firebending and spend it five at a time, which is more decisions than a rollout has in
    /// a turn and no loop.
    #[test]
    fn a_turn_with_more_decisions_than_a_rollout_has_is_no_failure() {
        let seed = 12_884_906_201;
        let card = CARDS.get("Sun Warriors").expect("Sun Warriors");
        let deck = fuzz_deck_from(seed, &with_basics(&[card]));
        let short = play_with_budget(
            seed,
            [&deck, &deck],
            true,
            Limits::DEFAULT.decisions_per_turn,
        );
        assert!(short.failure.is_some_and(|f| f.contains(OVER_BUDGET)));
        assert_eq!(play(seed, [&deck, &deck], true).failure, None);
    }

    /// Malicious Advice taps X target permanents, and Luminous Rebuke, in the same decks, costs
    /// less for some targets. To refuse an X too large to pay for, the game once tried every
    /// order of X targets, and this game never ended.
    #[test]
    fn a_game_with_x_targets_and_a_price_read_from_targets_ends() {
        let cards = ["Malicious Advice", "Luminous Rebuke", "Sun Warriors"]
            .map(|name| CARDS.get(name).expect("a card of the pool"));
        let jobs = pool_pass_jobs(0, 0, &cards);
        assert_eq!(jobs[0].seed, 0);
        assert_eq!(play_job(&jobs[0]).failure, None);
    }

    #[test]
    fn worker_limit_falls_back_to_one_and_clamps_to_available() {
        assert_eq!(parse_worker_limit(None, 8), 1);
        assert_eq!(parse_worker_limit(Some(""), 8), 1);
        assert_eq!(parse_worker_limit(Some("0"), 8), 1);
        assert_eq!(parse_worker_limit(Some("-2"), 8), 1);
        assert_eq!(parse_worker_limit(Some("many"), 8), 1);
        assert_eq!(parse_worker_limit(Some("1"), 8), 1);
        assert_eq!(parse_worker_limit(Some(" 3 "), 8), 3);
        assert_eq!(parse_worker_limit(Some("16"), 4), 4);
        assert_eq!(parse_worker_limit(Some("4"), 0), 1);
    }

    #[test]
    fn parallel_run_commits_byte_identical_report_and_bounds_workers() {
        struct FakeJob {
            pass: u64,
            game: u64,
            seed: u64,
            card: Option<&'static str>,
            failure: Option<&'static str>,
            widened: Option<&'static str>,
        }

        let jobs = [
            FakeJob {
                pass: 0,
                game: 0,
                seed: 10,
                card: None,
                failure: None,
                widened: Some("battlefield"),
            },
            FakeJob {
                pass: 0,
                game: 1,
                seed: 11,
                card: None,
                failure: Some("seed 11: boom"),
                widened: None,
            },
            FakeJob {
                pass: 2,
                game: 0,
                seed: 12,
                card: None,
                failure: None,
                widened: None,
            },
            FakeJob {
                pass: 3,
                game: 0,
                seed: 13,
                card: Some("Ant"),
                failure: Some("stalled on DecisionsPerTurn (None)"),
                widened: Some("stack"),
            },
        ];

        let run_with = |workers: usize, sync_out_of_order: bool| -> (String, usize) {
            let active = AtomicUsize::new(0);
            let peak = AtomicUsize::new(0);
            let gate = Mutex::new(false);
            let ready = Condvar::new();
            let mut out = String::new();
            run_jobs(
                &jobs,
                workers,
                |job| {
                    let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(now, Ordering::SeqCst);
                    if sync_out_of_order {
                        if job.seed == 10 {
                            // Hold the first job until a later job has finished so the commit
                            // path must buffer out-of-order completions.
                            let mut released = gate.lock().unwrap();
                            while !*released {
                                released = ready.wait(released).unwrap();
                            }
                        } else {
                            *gate.lock().unwrap() = true;
                            ready.notify_all();
                        }
                    }
                    active.fetch_sub(1, Ordering::SeqCst);
                    Line {
                        pass: job.pass,
                        game: job.game,
                        seed: job.seed,
                        decks: [vec!["Ant"], vec!["Bee"]],
                        card: job.card,
                        failure: job.failure.map(str::to_owned),
                        widened: job.widened,
                        decisions: Some(42),
                    }
                },
                |_job, line| {
                    out.push_str(&line.json());
                    out.push('\n');
                },
            );
            (out, peak.load(Ordering::SeqCst))
        };

        let (serial, serial_peak) = run_with(1, false);
        let (parallel, parallel_peak) = run_with(2, true);
        assert_eq!(serial_peak, 1);
        assert!(parallel_peak <= 2);
        assert_eq!(parallel, serial);
    }
}
