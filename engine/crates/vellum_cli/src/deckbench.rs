//! `vellum_cli deckbench --deck KEY --against KEY|goldfish --opponent AGENT --agents A,B,...
//! [--games N] [--seed N] [--work 3M] [--positions DIR] --out DIR` (`just deckbench`): how well
//! agents play one deck, for a shortcut deck such as `legacy-doomsday`.
//!
//! - **The seats.** The agent under test always plays `--deck`. The other seat plays
//!   `--against` with `--opponent` (a registered agent or a family, at `--work`); with
//!   `goldfish` it plays the agent `pass` on the same deck as `--deck`.
//! - **The seeds.** Game `i` uses seed `seed + i` for every agent, so all of them meet the same
//!   shuffles and the same opponent. The tested deck sits in seat 0 in even games and seat 1
//!   in odd ones, so play and draw are both covered.
//! - **Positions.** With `--positions DIR` game `i` starts from position `i mod len` of the
//!   set, the libraries reshuffled by the game's seed, as a ladder pair starts. Its decks must
//!   be `--deck` in the tested seat and `--against` in the other. Without it, a game starts
//!   from the shuffle.
//! - **The record.** One line per game in `DIR/games.jsonl` ([`DeckGame`]): the ladder's
//!   record of the game ([`crate::ladder::game::record_game`]) with the tested agent as side
//!   `a`, its `seed`, `seat` and the game index in `pair`. Transcripts go to
//!   `DIR/transcripts/`. A run started again with the same `--out` plays only the games it
//!   lacks, so it continues where it stopped and `--games` may be raised.
//! - **A game is a process.** The command plays each game in a child process,
//!   `vellum_cli deckbench-game` ([`game`]), as the ladder does, so that a crash ends only its
//!   game. A game whose process dies is played again from its log `DIR/logs/<game>.jsonl`, and
//!   one that dies twice at the same decision is recorded as crashed at that decision. A run
//!   continued does not play it again, and the report lists it beside the agent's counts.
//!   The library's tests play on threads ([`Runner`]).
//! - **The report.** Printed and written to `DIR/report.json` ([`report`]).

pub mod game;
mod report;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};

use crate::Catalog;
use crate::game::parse_work;
pub use crate::ladder::Runner;
use crate::ladder::{PROXY, entrant, resolve};
use crate::match_log::GameRecord;
use crate::match_log::files::{self, Log};
use crate::match_log::game as arena;
use crate::positions::{self, Position};
pub use report::{AgentReport, PairReport, Report};

/// The opponent that plays the tested deck's own list with the agent `pass`.
pub const GOLDFISH: &str = "goldfish";

const USAGE: &str = "usage: vellum_cli deckbench --deck KEY --against KEY|goldfish \
                     [--opponent AGENT] --agents A,B,... [--games N] [--seed N] [--work 3M] \
                     [--positions DIR] --out DIR\n\
                     The same --out continues its run, whose --games may be raised.";

/// A run to play.
#[derive(Clone, Debug)]
pub struct Bench {
    pub deck: String,
    /// The other seat's deck key, or [`GOLDFISH`].
    pub against: String,
    /// The other seat's agent; ignored against the goldfish.
    pub opponent: String,
    pub agents: Vec<String>,
    pub games: u32,
    pub seed: u64,
    pub work: u64,
    pub positions: Vec<(String, Position)>,
    pub out: PathBuf,
    /// How the games are played.
    pub runner: Runner,
}

/// A line of `games.jsonl`: the game's ladder record, whose side `a` is the tested agent,
/// beside the name of the agent that `a` is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeckGame {
    pub agent: String,
    #[serde(flatten)]
    pub record: GameRecord,
}

/// What a run's `header.json` keeps, which a run continued must agree with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Header {
    deck: String,
    against: String,
    opponent: String,
    seed: u64,
    work: u64,
    positions: Vec<String>,
}

impl Bench {
    fn header(&self) -> Header {
        Header {
            deck: self.deck.clone(),
            against: self.against.clone(),
            opponent: self.opponent.clone(),
            seed: self.seed,
            work: self.work,
            positions: self.positions.iter().map(|(n, _)| n.clone()).collect(),
        }
    }

    /// The seat the tested deck sits in for game `i`.
    fn seat(i: u32) -> usize {
        (i % 2) as usize
    }

    /// The deck keys of game `i`, by seat.
    fn decks(&self, i: u32) -> [String; 2] {
        let (deck, other) = (self.deck.clone(), self.other_deck().to_owned());
        if Self::seat(i) == 0 {
            [deck, other]
        } else {
            [other, deck]
        }
    }

    /// The deck of the other seat.
    fn other_deck(&self) -> &str {
        if self.against == GOLDFISH {
            &self.deck
        } else {
            &self.against
        }
    }

    /// The position game `i` starts from, if the run has a set.
    fn position(&self, i: u32) -> Option<&(String, Position)> {
        (!self.positions.is_empty()).then(|| &self.positions[i as usize % self.positions.len()])
    }
}

pub fn main(catalog: &'static Catalog, args: &[String]) -> Result<(), String> {
    let (mut deck, mut against, mut opponent, mut agents) = (None, None, None, None);
    let (mut games, mut seed, mut work) = (100, 0, PROXY);
    let (mut positions, mut out) = (Vec::new(), None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--deck" => deck = Some(value()?),
            "--against" => against = Some(value()?),
            "--opponent" => opponent = Some(value()?),
            "--agents" => {
                agents = Some(
                    value()?
                        .split(',')
                        .map(str::to_owned)
                        .collect::<Vec<String>>(),
                );
            }
            "--games" => games = crate::number(arg, &value()?)?,
            "--seed" => seed = crate::number(arg, &value()?)?,
            "--work" => {
                let v = value()?;
                work = parse_work(&v).ok_or_else(|| format!("--work: no budget {v:?}"))?;
            }
            "--positions" => positions = positions::load(Path::new(&value()?))?,
            "--out" => out = Some(PathBuf::from(value()?)),
            _ => return Err(format!("unknown argument {arg}\n{USAGE}")),
        }
    }
    let against = against.ok_or(USAGE)?;
    let opponent = match (opponent, against == GOLDFISH) {
        (_, true) => "pass".to_owned(),
        (Some(o), false) => resolve(&o, work)?,
        (None, false) => return Err(format!("--opponent is needed against a deck\n{USAGE}")),
    };
    let agents = agents
        .ok_or(USAGE)?
        .iter()
        .map(|a| resolve(a, work))
        .collect::<Result<Vec<_>, _>>()?;
    let bench = Bench {
        deck: deck.ok_or(USAGE)?,
        against,
        opponent,
        agents,
        games,
        seed,
        work,
        positions,
        out: out.ok_or(USAGE)?,
        runner: Runner::Processes(
            std::env::current_exe().map_err(|e| format!("finding this binary: {e}"))?,
        ),
    };
    let report = run(catalog, &bench, |done, total| {
        let line = format!("deckbench: {done} of {total} games");
        crate::progress::report(&line);
        eprintln!("{line}");
    })?;
    print!("{}", report.text());
    Ok(())
}

/// Plays the games of `b` that its `out` lacks, calling `progress` with the games done and
/// the games to play after each, and writes and returns the report.
pub fn run(
    catalog: &'static Catalog,
    b: &Bench,
    progress: impl Fn(usize, usize) + Sync,
) -> Result<Report, String> {
    for sub in ["transcripts", "logs"] {
        let dir = b.out.join(sub);
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let _lock = files::lock(&b.out)?;
    check_header(b)?;
    // A game's process reads the positions from the run's directory.
    if !b.positions.is_empty() {
        positions::write(&b.out.join("positions"), &b.positions)?;
    }
    let entrants = b
        .agents
        .iter()
        .map(|a| entrant(a))
        .collect::<Result<Vec<_>, _>>()?;
    let opponent = entrant(&b.opponent)?;
    let path = b.out.join("games.jsonl");
    let done: Vec<DeckGame> = files::read(&path)?;
    let mut todo = Vec::new();
    for i in 0..b.games {
        for (a, name) in b.agents.iter().enumerate() {
            if !done.iter().any(|g| &g.agent == name && g.record.pair == i) {
                todo.push((i, a));
            }
        }
    }
    let mut log = Log::open(&path)?;
    match &b.runner {
        Runner::Threads => on_threads(catalog, b, &entrants, &opponent, &todo, log, &progress)?,
        Runner::Processes(exe) => game::on_processes(exe, b, &todo, &mut log, &progress)?,
    }
    let games: Vec<DeckGame> = files::read::<DeckGame>(&path)?
        .into_iter()
        .filter(|g| g.record.pair < b.games && b.agents.contains(&g.agent))
        .collect();
    let report = report::report(&b.agents, &games);
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    files::write_whole(&b.out.join("report.json"), json.as_bytes())?;
    Ok(report)
}

/// Writes `header.json`, or refuses a run that disagrees with the one in `out`.
fn check_header(b: &Bench) -> Result<(), String> {
    let path = b.out.join("header.json");
    let header = b.header();
    if let Ok(text) = fs::read_to_string(&path) {
        let old: Header =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if old == header {
            return Ok(());
        }
        return Err(format!(
            "{} holds a run of other settings: {old:?}",
            b.out.display()
        ));
    }
    let json = serde_json::to_string_pretty(&header).map_err(|e| e.to_string())? + "\n";
    files::write_whole(&path, json.as_bytes())
}

/// Plays the games `todo` of `b` on threads of this process, as many at once as Ignite grants
/// cores, appending each game's record to `games`. A game that fails ends the run.
fn on_threads(
    catalog: &'static Catalog,
    b: &Bench,
    entrants: &[arena::Entrant],
    opponent: &arena::Entrant,
    todo: &[(u32, usize)],
    games: Log,
    progress: &(impl Fn(usize, usize) + Sync),
) -> Result<(), String> {
    let log = Mutex::new(games);
    let finished = AtomicUsize::new(0);
    let next = AtomicUsize::new(0);
    let failure: Mutex<Option<String>> = Mutex::new(None);
    crate::workers::growing(|| {
        let Some(&(i, a)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else {
            return false;
        };
        if failure.lock().unwrap().is_some() {
            return false;
        }
        let played = game::play(catalog, b, i, &b.agents[a], [&entrants[a], opponent], None)
            .and_then(|game| log.lock().unwrap().append(&game));
        match played {
            Ok(()) => {
                progress(finished.fetch_add(1, Ordering::Relaxed) + 1, todo.len());
                true
            }
            Err(e) => {
                failure.lock().unwrap().get_or_insert(e);
                false
            }
        }
    });
    match failure.into_inner().unwrap() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
