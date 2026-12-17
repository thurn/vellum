//! `vellum_cli deckbench --deck KEY --against KEY|goldfish --opponent AGENT --agents A,B,...
//! [--games N] [--seed N] [--work 3M] [--positions DIR] --out DIR` (`just deckbench`): how well
//! agents play one deck, for a combo deck such as `legacy-doomsday`.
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
//! - **The report.** Printed and written to `DIR/report.json` ([`report`]).

mod report;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};
use vellum_engine::Outcome;

use crate::Catalog;
use crate::game::{keyed_table, parse_work};
use crate::ladder::game::{build, record_game};
use crate::ladder::{PROXY, entrant, resolve};
use crate::match_log::files::{self, Log};
use crate::match_log::game::{self as arena, Game, Resume, Start};
use crate::match_log::{GameRecord, Verdict};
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
    let transcripts = b.out.join("transcripts");
    fs::create_dir_all(&transcripts).map_err(|e| format!("{}: {e}", transcripts.display()))?;
    let _lock = files::lock(&b.out)?;
    check_header(b)?;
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
    let log = Mutex::new(Log::open(&path)?);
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
        let played = play(catalog, b, i, &b.agents[a], [&entrants[a], &opponent])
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
    if let Some(e) = failure.into_inner().unwrap() {
        return Err(e);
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
    match fs::read_to_string(&path) {
        Ok(text) => {
            let old: Header = serde_json::from_str(&text).map_err(|e| format!("{path:?}: {e}"))?;
            if old == header {
                Ok(())
            } else {
                Err(format!(
                    "{} holds a run of other settings: {old:?}",
                    b.out.display()
                ))
            }
        }
        Err(_) => {
            let json = serde_json::to_string_pretty(&header).map_err(|e| e.to_string())? + "\n";
            files::write_whole(&path, json.as_bytes())
        }
    }
}

/// Plays game `i` of `b` for `agent`, whose entrant is `seated[0]` and the opponent's
/// `seated[1]`, and writes its transcript.
fn play(
    catalog: &'static Catalog,
    b: &Bench,
    i: u32,
    agent: &str,
    seated: [&arena::Entrant; 2],
) -> Result<DeckGame, String> {
    let seat = Bench::seat(i);
    let seed = b.seed + u64::from(i);
    let (deck, other) = (b.deck.clone(), b.other_deck().to_owned());
    let decks = if seat == 0 {
        [deck, other]
    } else {
        [other, deck]
    };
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
    let game = Game {
        seed,
        entrants: by_seat,
        from: [Resume::At(vellum_search::AgentDecision(0)); 2],
        until: None,
        start: Some(start),
    };
    let key = format!("{}-game{i:04}", agent.replace(['/', '@'], "_"));
    // Called on a `workers::growing` thread, whose stack is large enough to search on.
    let played = arena::play(&t, &game, &build, &[], |_| Ok(()), |_, _, _| Ok(()))
        .map_err(|stop| format!("{key} (seed {seed}): {stop}"))?;
    files::write_whole(
        &b.out.join("transcripts").join(format!("{key}.txt")),
        played.transcript.as_bytes(),
    )?;
    let mut record = GameRecord {
        game: key,
        a: agent.to_owned(),
        b: b.opponent.clone(),
        pair: i,
        seed,
        decks: Some(decks),
        seat: seat as u8,
        outcome: match played.outcome {
            Outcome::Win(w) if w.index() == seat => Verdict::Win,
            Outcome::Win(_) => Verdict::Loss,
            Outcome::Draw => Verdict::Draw,
            Outcome::Stalled(_) => Verdict::Stalled,
        },
        turns: 0,
        decisions: 0,
        searched: [0; 2],
        iterations: [0; 2],
        work: [0; 2],
        crashed_at: None,
        position: position.map(|(name, _)| name.clone()),
        end: None,
        stats: None,
    };
    record_game(&mut record, &played, seat);
    Ok(DeckGame {
        agent: agent.to_owned(),
        record,
    })
}
