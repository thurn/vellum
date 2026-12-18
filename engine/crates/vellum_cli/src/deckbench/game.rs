//! One game of a `deckbench` run, and `vellum_cli deckbench-game --bench DIR --agent NAME
//! --game I`, the process the `deckbench` command plays each game in.
//!
//! A game is a process so that a crash in it ends only that game
//! ([`crate::ladder::processes`]): the `search` profile aborts on a panic. The command reads
//! the run from `DIR/header.json` (and its `positions/`), plays game `I` for agent `NAME` or
//! continues it from its log `DIR/logs/<game>.jsonl`, and writes the game's [`DeckGame`] to
//! `DIR/results/<game>.json`. Its exit codes are the ladder's: [`FINISHED`] when the game is
//! finished, [`BUSY`] when another process holds the game's lock `DIR/logs/<game>.lock`, and
//! [`UNPLAYABLE`] when the run cannot be read. A game whose process dies twice at the same
//! decision is recorded with [`Verdict::Crashed`] and that decision, and the run goes on.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use vellum_engine::Outcome;

use super::{Bench, DeckGame, Header};
use crate::Catalog;
use crate::game::keyed_table;
use crate::ladder::game::{build, crash_at, record_game, resume_points};
use crate::ladder::processes::{self, BUSY, Ended, FINISHED, UNPLAYABLE};
use crate::ladder::{Runner, entrant};
use crate::match_log::files::{self, Log};
use crate::match_log::game::{self as arena, Game, GameDecision, Line, Start};
use crate::match_log::{GameRecord, Verdict};

const USAGE: &str = "usage: vellum_cli deckbench-game --bench DIR --agent NAME --game I";

/// Runs `deckbench-game` with `args`.
pub fn main(catalog: &'static Catalog, args: &[String]) -> ExitCode {
    let fail = |code: u8, e: &str| {
        eprintln!("vellum_cli deckbench-game: {e}");
        ExitCode::from(code)
    };
    let (b, agent, i) = match parse(args) {
        Ok(found) => found,
        Err(e) => return fail(UNPLAYABLE, &e),
    };
    let entrants = match entrant(&agent).and_then(|a| Ok([a, entrant(&b.opponent)?])) {
        Ok(entrants) => entrants,
        Err(e) => return fail(UNPLAYABLE, &e),
    };
    let key = key(&agent, i);
    let _lock = match files::lock_file(&lock_path(&b.out, &key)) {
        Ok(Ok(lock)) => lock,
        Ok(Err(holder)) => {
            return fail(BUSY, &format!("{key} is being played by process {holder}"));
        }
        Err(e) => return fail(UNPLAYABLE, &e),
    };
    #[cfg(windows)]
    if let Err(error) = crate::ladder::disable_execution_speed_throttling() {
        eprintln!("deckbench-game: could not disable Windows execution speed throttling: {error}");
    }
    let abort_at = crash_at(&key);
    let finished = crate::workers::run(|| {
        let game = play(
            catalog,
            &b,
            i,
            &agent,
            [&entrants[0], &entrants[1]],
            abort_at,
        )?;
        let json = serde_json::to_string_pretty(&game).map_err(|e| e.to_string())? + "\n";
        let results = b.out.join("results");
        fs::create_dir_all(&results).map_err(|e| format!("{}: {e}", results.display()))?;
        files::write_whole(&result_path(&b.out, &key), json.as_bytes())
    });
    match finished {
        Ok(()) => ExitCode::from(FINISHED),
        // A game that fails is a crash: the run plays it again, then records it crashed.
        Err(e) => fail(1, &e),
    }
}

/// The run, agent and game index `args` name.
fn parse(args: &[String]) -> Result<(Bench, String, u32), String> {
    let (mut dir, mut agent, mut game) = (None, None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--bench" => dir = Some(PathBuf::from(value()?)),
            "--agent" => agent = Some(value()?),
            "--game" => game = Some(crate::number(arg, &value()?)?),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let (Some(dir), Some(agent), Some(game)) = (dir, agent, game) else {
        return Err(USAGE.to_owned());
    };
    Ok((open(&dir, &agent)?, agent, game))
}

/// The run in `dir`, from its `header.json` and `positions/`, for `agent` alone. A game does
/// not need the run's other agents or its count of games.
fn open(dir: &Path, agent: &str) -> Result<Bench, String> {
    let path = dir.join("header.json");
    let at = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let text = fs::read_to_string(&path).map_err(|e| at(&e))?;
    let h: Header = serde_json::from_str(&text).map_err(|e| at(&e))?;
    let positions = if h.positions.is_empty() {
        Vec::new()
    } else {
        let all = crate::positions::load(&dir.join("positions"))?;
        h.positions
            .iter()
            .map(|name| {
                all.iter()
                    .find(|(n, _)| n == name)
                    .cloned()
                    .ok_or_else(|| at(&format!("names position {name:?}, not in positions/")))
            })
            .collect::<Result<_, _>>()?
    };
    Ok(Bench {
        deck: h.deck,
        against: h.against,
        opponent: h.opponent,
        agents: vec![agent.to_owned()],
        games: 0,
        seed: h.seed,
        work: h.work,
        positions,
        out: dir.to_owned(),
        runner: Runner::Threads,
    })
}

/// Game `i` of `agent`'s name, in its record and its files.
pub(super) fn key(agent: &str, i: u32) -> String {
    format!("{}-game{i:04}", agent.replace(['/', '@'], "_"))
}

/// The log of game `key` in run directory `dir`.
fn log_path(dir: &Path, key: &str) -> PathBuf {
    dir.join("logs").join(format!("{key}.jsonl"))
}

/// The lock a process playing game `key` holds.
fn lock_path(dir: &Path, key: &str) -> PathBuf {
    dir.join("logs").join(format!("{key}.lock"))
}

/// Where the process playing game `key` writes its record.
fn result_path(dir: &Path, key: &str) -> PathBuf {
    dir.join("results").join(format!("{key}.json"))
}

/// The record of game `i` of `b` for `agent` with nothing played yet.
fn unplayed(b: &Bench, i: u32, agent: &str, outcome: Verdict) -> DeckGame {
    let seat = Bench::seat(i);
    DeckGame {
        agent: agent.to_owned(),
        record: GameRecord {
            game: key(agent, i),
            a: agent.to_owned(),
            b: b.opponent.clone(),
            pair: i,
            seed: b.seed + u64::from(i),
            decks: Some(b.decks(i)),
            seat: seat as u8,
            outcome,
            turns: 0,
            decisions: 0,
            searched: [0; 2],
            iterations: [0; 2],
            work: [0; 2],
            crashed_at: None,
            position: b.position(i).map(|(name, _)| name.clone()),
            end: None,
            stats: None,
        },
    }
}

/// The record of game `i` of `b` for `agent`, whose process died twice before asking decision
/// `at`.
fn crashed(b: &Bench, i: u32, agent: &str, at: GameDecision) -> DeckGame {
    let mut game = unplayed(b, i, agent, Verdict::Crashed);
    game.record.decisions = at.0 as u32;
    game.record.crashed_at = Some(at);
    game
}

/// Plays game `i` of `b` for `agent`, whose entrant is `seated[0]` and the opponent's
/// `seated[1]`, or continues it from its log, appending each decision to the log as it is
/// made, and writes its transcript. With `abort_at`, the process aborts before that decision
/// is asked.
pub(super) fn play(
    catalog: &'static Catalog,
    b: &Bench,
    i: u32,
    agent: &str,
    seated: [&arena::Entrant; 2],
    abort_at: Option<GameDecision>,
) -> Result<DeckGame, String> {
    let seat = Bench::seat(i);
    let seed = b.seed + u64::from(i);
    let decks = b.decks(i);
    let position = b.position(i);
    if let Some((name, p)) = position
        && p.decks != decks
    {
        return Err(format!(
            "position {name} is of {:?}, but game {i} needs {decks:?}",
            p.decks
        ));
    }
    let t = keyed_table(catalog, &decks)?;
    let start = match position {
        Some((_, p)) => Start::at(&t, &p.board, seed)?,
        None => Start::deal(&t, seed)?,
    };
    // The entrants sit by seat: the tested agent in `seat`.
    let by_seat = if seat == 0 {
        [seated[0], seated[1]]
    } else {
        [seated[1], seated[0]]
    };
    let key = key(agent, i);
    let path = log_path(&b.out, &key);
    let logged: Vec<Line> = files::read(&path)?;
    let mut log = Log::open(&path)?;
    let play = |logged: &[Line], log: &mut Log| {
        let game = Game {
            seed,
            entrants: by_seat,
            from: resume_points(logged),
            until: None,
            start: Some(start.clone()),
        };
        // Called on a thread whose stack is large enough to search on.
        arena::play(
            &t,
            &game,
            &build,
            logged,
            |d| {
                if abort_at == Some(d) {
                    std::process::abort();
                }
                Ok(())
            },
            // A searched line is synced: it took seconds to make. Any other is cheaper to make
            // again than to sync, and the next sync covers it.
            |_, line, _| log.write(line, line.search.is_some()),
        )
    };
    let played = match play(&logged, &mut log) {
        // A log this binary does not replay to its end was written by another build.
        Err(stop) if !logged.is_empty() => {
            eprintln!("deckbench: {key}: {stop}: the binary has changed, so it starts again");
            log.clear()?;
            play(&[], &mut log)
        }
        played => played,
    }
    .map_err(|stop| format!("{key} (seed {seed}): {stop}"))?;
    files::write_whole(
        &b.out.join("transcripts").join(format!("{key}.txt")),
        played.transcript.as_bytes(),
    )?;
    let mut game = unplayed(
        b,
        i,
        agent,
        match played.outcome {
            Outcome::Win(w) if w.index() == seat => Verdict::Win,
            Outcome::Win(_) => Verdict::Loss,
            Outcome::Draw => Verdict::Draw,
            Outcome::Stalled(_) => Verdict::Stalled,
        },
    );
    record_game(&mut game.record, &played, seat);
    Ok(game)
}

/// The games of run `b` still to play, each a game index and an agent's index in `b.agents`,
/// numbered by their place in `todo`, and each played by `exe deckbench-game`.
struct BenchGames<'a> {
    exe: &'a Path,
    b: &'a Bench,
    todo: &'a [(u32, usize)],
}

impl BenchGames<'_> {
    /// The agent and game index of job `g`.
    fn job(&self, g: u32) -> (&str, u32) {
        let (i, a) = self.todo[g as usize];
        (&self.b.agents[a], i)
    }

    fn game_key(&self, g: u32) -> String {
        let (agent, i) = self.job(g);
        key(agent, i)
    }
}

impl processes::Games for BenchGames<'_> {
    fn command(&self, g: u32) -> Command {
        let (agent, i) = self.job(g);
        let mut c = Command::new(self.exe);
        c.arg("deckbench-game")
            .arg("--bench")
            .arg(&self.b.out)
            .arg("--agent")
            .arg(agent)
            .arg("--game")
            .arg(i.to_string());
        c
    }

    fn key(&self, g: u32) -> String {
        format!("deckbench: {}", self.game_key(g))
    }

    fn log(&self, g: u32) -> PathBuf {
        log_path(&self.b.out, &self.game_key(g))
    }

    fn lock(&self, g: u32) -> PathBuf {
        lock_path(&self.b.out, &self.game_key(g))
    }
}

/// Plays the games `todo` of `b`, each in a child process of `exe`, as many at once as Ignite
/// grants cores, appending each game's record to `games` and calling `progress` with the games
/// done and the games to play after each.
pub(super) fn on_processes(
    exe: &Path,
    b: &Bench,
    todo: &[(u32, usize)],
    games: &mut Log,
    progress: &impl Fn(usize, usize),
) -> Result<(), String> {
    let jobs = BenchGames { exe, b, todo };
    let all: Vec<u32> = (0..todo.len() as u32).collect();
    let mut finished = 0;
    processes::run(&jobs, &all, crate::workers::granted, |g, end| {
        let (agent, i) = jobs.job(g);
        let game = match end {
            Ended::Finished => {
                let path = result_path(&b.out, &key(agent, i));
                let at = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
                let text = fs::read_to_string(&path).map_err(|e| at(&e))?;
                serde_json::from_str(&text).map_err(|e| at(&e))?
            }
            Ended::Crashed(at) => crashed(b, i, agent, at),
        };
        games.append(&game)?;
        finished += 1;
        progress(finished, todo.len());
        Ok(true)
    })
}
