//! One game of a match, and `vellum_cli ladder-game --match DIR --game N`, the process the
//! `ladder` command plays each game in.
//!
//! A game is a process because a thread cannot contain its crash: the `search` profile aborts
//! on a panic, and a stack overflow kills the process whatever the profile. The command reads
//! the match from `DIR/header.json` (and its `positions/`), plays game `N` or continues it from
//! its log, as the match on threads does, and writes the game's [`GameRecord`] to
//! `DIR/results/<game>.json`. It exits [`FINISHED`] when the game is finished. While it plays it
//! holds the lock on `DIR/logs/<game>.lock`, and if another process holds that lock it exits
//! [`BUSY`] at once: a match whose own process was killed leaves its games playing on, and the
//! match run again must not play one twice at the same time.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vellum_engine::Small;
use vellum_engine::{GameTable, Outcome};
use vellum_search::{AgentDecision, Budget, GameAgent, LongSearch, Widening};

use super::processes;
use super::{Bar, Header, Match, Progress, Runner, Shared, Sprt, entrant};
use crate::Catalog;
use crate::game::{game_table, keyed_table};
use crate::match_log::files::{self, Log};
use crate::match_log::game::{self as arena, Entrant, Game, GameDecision, Line, Resume, Start};
use crate::match_log::{GameRecord, Verdict as GameVerdict};
use crate::tournament::game_seed;
use vellum_card_names::decks::test_pairing_keys;

pub use super::processes::{BUSY, FINISHED, UNPLAYABLE};

const USAGE: &str = "usage: vellum_cli ladder-game --match DIR --game N";

/// Runs `ladder-game` with `args`.
pub fn main(catalog: &'static Catalog, args: &[String]) -> ExitCode {
    let fail = |code: u8, e: &str| {
        eprintln!("vellum_cli ladder-game: {e}");
        ExitCode::from(code)
    };
    let (m, g) = match parse(args) {
        Ok(found) => found,
        Err(e) => return fail(UNPLAYABLE, &e),
    };
    let entrants = match entrant(&m.challenger).and_then(|a| Ok([a, entrant(&m.champion)?])) {
        Ok(entrants) => entrants,
        Err(e) => return fail(UNPLAYABLE, &e),
    };
    let key = key(g);
    let _lock = match files::lock_file(&lock_path(&m.out, g)) {
        Ok(Ok(lock)) => lock,
        Ok(Err(holder)) => {
            return fail(BUSY, &format!("{key} is being played by process {holder}"));
        }
        Err(e) => return fail(UNPLAYABLE, &e),
    };
    #[cfg(windows)]
    if let Err(error) = super::disable_execution_speed_throttling() {
        eprintln!("ladder-game: could not disable Windows execution speed throttling: {error}");
    }
    let abort_at = crash_at(&key);
    let finished = crate::workers::run(|| {
        let (record, _) = play_one(catalog, &m, &entrants, g, abort_at)?;
        let json = serde_json::to_string_pretty(&record).map_err(|e| e.to_string())? + "\n";
        let results = m.out.join("results");
        fs::create_dir_all(&results).map_err(|e| format!("{}: {e}", results.display()))?;
        files::write_whole(&result_path(&m.out, g), json.as_bytes())
    });
    match finished {
        Ok(()) => ExitCode::from(FINISHED),
        // A game that fails is a crash: the match plays it again, then records it crashed.
        Err(e) => fail(1, &e),
    }
}

/// The match and game `args` name.
fn parse(args: &[String]) -> Result<(Match, u32), String> {
    let (mut dir, mut game) = (None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--match" => dir = Some(PathBuf::from(value()?)),
            "--game" => game = Some(crate::number(arg, &value()?)?),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let (Some(dir), Some(game)) = (dir, game) else {
        return Err(USAGE.to_owned());
    };
    Ok((open(&dir)?, game))
}

/// The match whose directory is `dir`, from its `header.json`. The cap is not kept there and a
/// game does not need it.
fn open(dir: &Path) -> Result<Match, String> {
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
    Ok(Match {
        bar: Bar::named(&h.bar).ok_or_else(|| at(&format!("no bar {:?}", h.bar)))?,
        challenger: h.challenger,
        champion: h.champion,
        work: h.work,
        cap: 0,
        seed: h.seed,
        out: dir.to_owned(),
        positions,
        runner: Runner::Threads,
    })
}

/// The decision of game `key` to abort before asking, from `VELLUM_CRASH_AT=<game>:<decision>`.
/// Only tests set it, to stand for a game that crashes the process at a decision.
pub(crate) fn crash_at(key: &str) -> Option<GameDecision> {
    let v = std::env::var("VELLUM_CRASH_AT").ok()?;
    let (game, decision) = v.rsplit_once(':')?;
    if game != key {
        return None;
    }
    decision.parse().ok().map(GameDecision)
}

/// Game `game` of a match: pair `game / 2`, the challenger in seat `game % 2`.
pub(super) fn key(game: u32) -> String {
    format!("pair{:04}-seat{}", game / 2, game % 2)
}

/// Game `g`'s log in match directory `dir`.
pub(super) fn log_path(dir: &Path, g: u32) -> PathBuf {
    dir.join("logs").join(format!("{}.jsonl", key(g)))
}

/// The lock a process playing game `g` holds.
pub(super) fn lock_path(dir: &Path, g: u32) -> PathBuf {
    dir.join("logs").join(format!("{}.lock", key(g)))
}

/// Where the process playing game `g` writes its record.
pub(super) fn result_path(dir: &Path, g: u32) -> PathBuf {
    dir.join("results").join(format!("{}.json", key(g)))
}

/// Builds a seat's agent; a registered one searches on its own thread.
pub(crate) fn build(
    t: &GameTable,
    e: &Entrant,
    seed: u64,
    from: AgentDecision,
) -> Result<Box<dyn GameAgent>, String> {
    match e {
        Entrant::Search(settings) => Ok(Box::new(Widening::new(LongSearch::<Small>::resumed(
            t, *settings, seed, from,
        )))),
        Entrant::Adaptive(settings) => Ok(Box::new(Widening::new(
            LongSearch::<Small>::resumed(t, *settings, seed, from).adaptive(None),
        ))),
        Entrant::Fixed(name) => {
            let info =
                vellum_search::agent(name).ok_or_else(|| format!("no agent is named {name:?}"))?;
            let budget = Budget {
                parallel: false,
                ..Budget::DEFAULT
            };
            Ok((info.new)(t, seed, budget))
        }
    }
}

/// The keys of the decks game `g` of match `m` is played with, by seat: its start position's;
/// in a match with positions, a shuffle pair's decks from the set ([`Match::shuffle_decks`]);
/// or else the test deck pairing of its seed. Both games of a pair play the same decks, the
/// challenger in the first seat and then in the second.
pub(super) fn decks(m: &Match, g: u32) -> [String; 2] {
    match (m.position(g / 2), m.shuffle_decks(g / 2)) {
        (Some((_, p)), _) => p.decks.clone(),
        (None, Some(decks)) => decks.clone(),
        (None, None) => test_pairing_keys(game_seed(m.seed, 0, g / 2)).map(str::to_owned),
    }
}

/// The table game `g` of match `m` is played on ([`decks`]).
fn table(catalog: &'static Catalog, m: &Match, g: u32) -> Result<GameTable, String> {
    if m.positions.is_empty() {
        return Ok(game_table(catalog, None, game_seed(m.seed, 0, g / 2))?.1);
    }
    keyed_table(catalog, &decks(m, g))
}

/// Game `g`'s record with nothing played yet: who sat where, its seed, decks and position.
fn unplayed(m: &Match, g: u32, outcome: GameVerdict) -> GameRecord {
    GameRecord {
        game: key(g),
        a: m.challenger.clone(),
        b: m.champion.clone(),
        pair: g / 2,
        seed: game_seed(m.seed, 0, g / 2),
        decks: Some(decks(m, g)),
        seat: (g % 2) as u8,
        outcome,
        turns: 0,
        decisions: 0,
        searched: [0; 2],
        iterations: [0; 2],
        work: [0; 2],
        crashed_at: None,
        position: m.position(g / 2).map(|(name, _)| name.clone()),
        end: None,
        stats: None,
    }
}

/// The record of game `g`, whose process died twice before asking decision `at`.
pub(super) fn crashed(m: &Match, g: u32, at: GameDecision) -> GameRecord {
    GameRecord {
        decisions: at.0 as u32,
        crashed_at: Some(at),
        ..unplayed(m, g, GameVerdict::Crashed)
    }
}

/// Plays game `g` of match `m` on its decks ([`decks`]), or continues it from its log, appending each decision's line
/// to the log as it is made, and writes its transcript. With `abort_at`, the process aborts
/// before that decision is asked.
pub(super) fn play_one(
    catalog: &'static Catalog,
    m: &Match,
    entrants: &[Entrant; 2],
    g: u32,
    abort_at: Option<GameDecision>,
) -> Result<(GameRecord, arena::Played), String> {
    let t = &table(catalog, m, g)?;
    let seat = (g % 2) as usize;
    let seated = if seat == 0 {
        [&entrants[0], &entrants[1]]
    } else {
        [&entrants[1], &entrants[0]]
    };
    let seed = game_seed(m.seed, 0, g / 2);
    let start = m
        .position(g / 2)
        .map(|(_, p)| Start::at(t, &p.board, seed))
        .transpose()?;
    let key = key(g);
    let path = log_path(&m.out, g);
    let logged: Vec<Line> = files::read(&path)?;
    let mut log = Log::open(&path)?;
    let play = |logged: &[Line], log: &mut Log| {
        let game = Game {
            seed,
            entrants: seated,
            from: resume_points(logged),
            until: None,
            start: start.clone(),
        };
        arena::play(
            t,
            &game,
            &build,
            logged,
            |i| {
                if abort_at == Some(i) {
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
            eprintln!("ladder: {key}: {stop}: the binary has changed, so it starts again");
            log.clear()?;
            play(&[], &mut log)
        }
        played => played,
    }
    .map_err(|stop| format!("{key} (seed {seed}): {stop}"))?;
    files::write_whole(
        &m.out.join("transcripts").join(format!("{key}.txt")),
        played.transcript.as_bytes(),
    )?;
    let mut record = unplayed(
        m,
        g,
        match played.outcome {
            Outcome::Win(w) if w.index() == seat => GameVerdict::Win,
            Outcome::Win(_) => GameVerdict::Loss,
            Outcome::Draw => GameVerdict::Draw,
            Outcome::Stalled(_) => GameVerdict::Stalled,
        },
    );
    record_game(&mut record, &played, seat);
    Ok((record, played))
}

/// Fills `record` from the finished game `played`, in which the record's first side sat in
/// seat `seat`: its length, what each side searched and spent, how the game ended and the
/// counts of each side ([`SeatStats`](crate::match_log::stats::SeatStats): land turns, pile spells and the prover's). The one
/// place a game's record is made, for the ladder and for any other match that reports as it
/// does.
pub fn record_game(record: &mut GameRecord, played: &arena::Played, seat: usize) {
    record.turns = played.turns;
    record.decisions = played.lines.len() as u32;
    for l in &played.lines {
        // Sides are the challenger's then the champion's.
        let side = usize::from(usize::from(l.seat) != seat);
        if let Some(s) = &l.search {
            record.searched[side] += 1;
            record.iterations[side] += u64::from(s.rollouts);
            record.work[side] += s.work;
        }
    }
    record.end = played.stats.end;
    record.stats = Some([seat, 1 - seat].map(|i| played.stats.seats[i]));
}

/// Where each seat's search starts again on a game continued through `logged`: the point its
/// last line there says a rebuilt agent must start from, or its first decision.
pub(crate) fn resume_points(logged: &[Line]) -> [Resume; 2] {
    [0, 1].map(|seat| {
        let last = logged.iter().rev().find(|l| l.seat == seat);
        Resume::At(last.and_then(|l| l.resume).unwrap_or(AgentDecision(0)))
    })
}

/// The games of match `m`, each played by `exe ladder-game` ([`main`]).
struct LadderGames<'a> {
    exe: &'a Path,
    m: &'a Match,
}

impl processes::Games for LadderGames<'_> {
    fn command(&self, g: u32) -> std::process::Command {
        let mut c = std::process::Command::new(self.exe);
        c.arg("ladder-game")
            .arg("--match")
            .arg(&self.m.out)
            .arg("--game")
            .arg(g.to_string());
        c
    }

    fn key(&self, g: u32) -> String {
        format!("ladder: {}", key(g))
    }

    fn log(&self, g: u32) -> PathBuf {
        log_path(&self.m.out, g)
    }

    fn lock(&self, g: u32) -> PathBuf {
        lock_path(&self.m.out, g)
    }
}

/// Plays games `todo` of match `m`, each in a child process of `exe`, [`games_at_once`](super::games_at_once) at a
/// time, until they are played or the test decides. Games already started when it decides
/// finish and are recorded, but not counted.
pub(super) fn on_processes(
    exe: &Path,
    m: &Match,
    sprt: Option<Sprt>,
    todo: &[u32],
    mut sh: Shared,
    progress: &mut Progress<'_>,
) -> Result<Shared, String> {
    if sh.verdict.is_some() {
        return Ok(sh);
    }
    let games = LadderGames { exe, m };
    processes::run(&games, todo, super::games_at_once, |g, end| {
        let record = match end {
            processes::Ended::Finished => {
                let path = result_path(&m.out, g);
                let at = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
                let text = fs::read_to_string(&path).map_err(|e| at(&e))?;
                serde_json::from_str(&text).map_err(|e| at(&e))?
            }
            processes::Ended::Crashed(at) => crashed(m, g, at),
        };
        let log = files::read::<Line>(&log_path(&m.out, g))?;
        sh.finish(m, sprt, &record, &log)?;
        progress(sh.pairs, sh.halves.len(), sprt);
        Ok(sh.verdict.is_none())
    })?;
    Ok(sh)
}
