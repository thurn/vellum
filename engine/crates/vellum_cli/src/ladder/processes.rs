//! Games played as child processes of this executable, for the `ladder` (`vellum_cli
//! ladder-game`, [`super::game`]) and `deckbench` (`vellum_cli deckbench-game`,
//! [`crate::deckbench::game`]) commands: at most a given number at a time, each started again
//! when its process dies, and reported as crashed when it dies twice at the same decision.
//!
//! A game is a process because a thread cannot contain its crash: the `search` profile aborts
//! on a panic, and a stack overflow kills the process whatever the profile.
//!
//! - **A death.** A game whose process exits other than [`FINISHED`] is started again, and
//!   continues from its log. If it dies again with its log no longer than at its last death,
//!   it is reported crashed at the decision its log ends before. A death at a later decision
//!   starts the count again.
//! - **A hang.** A game whose log gains no line for [`HANG`] is killed, and that is a death.
//! - **Orphans.** When the command's own process is killed, its games play on. Run again, the
//!   command starts a game only when it can take the game's lock, which the orphan holds until
//!   it exits, so no game is played by two processes at once.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::match_log::files;
use crate::match_log::game::{GameDecision, Line};

/// The exit code of a finished game, whose record its process has written.
pub const FINISHED: u8 = 0;
/// The exit code when another process holds the game's lock: the game was not started.
pub const BUSY: u8 = 75;
/// The exit code when the process could not read its arguments or its run: no game of the run
/// can be played, so the run stops.
pub const UNPLAYABLE: u8 = 2;

/// How long a game may go without adding a line to its log before it is killed as hung. No
/// decision at any budget in use takes a tenth of this.
const HANG: Duration = Duration::from_hours(1);

/// How often the command looks at its games' processes. Standard Rust has no wait for any one
/// of several children, and a game takes seconds at the least.
const POLL: Duration = Duration::from_millis(20);

/// The games of one run, as its child processes play them. A game is named by a number the
/// run gives it.
pub(crate) trait Games {
    /// The command that plays game `g`. Its standard input and output are discarded.
    fn command(&self, g: u32) -> Command;
    /// Game `g`'s name in messages.
    fn key(&self, g: u32) -> String;
    /// Game `g`'s log, a line per decision ([`Line`]), which its process appends to.
    fn log(&self, g: u32) -> PathBuf;
    /// The lock the process playing game `g` holds.
    fn lock(&self, g: u32) -> PathBuf;
}

/// How a game's processes ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    /// The game finished, and its process wrote its record.
    Finished,
    /// Its process died twice before asking this decision.
    Crashed(GameDecision),
}

/// A game being played by a child process.
struct Playing {
    g: u32,
    child: Child,
    /// Its log's length in bytes when last looked at, and when that length last changed.
    len: u64,
    since: Instant,
}

/// What the run has seen of its games' processes.
struct Children<'a, G: Games> {
    games: &'a G,
    /// The games still to start, in order.
    waiting: BTreeSet<u32>,
    playing: Vec<Playing>,
    /// Each game whose process has died, with the lines its log held at the last death.
    died: BTreeMap<u32, usize>,
}

/// Plays games `todo`, each in a child process, with at most `limit()` playing at once, and
/// passes each game's end to `ended`, which returns whether to start more games. Once it
/// returns false, the games already playing finish and are passed to it, and no game is
/// started.
pub(crate) fn run<G: Games>(
    games: &G,
    todo: &[u32],
    limit: impl Fn() -> usize,
    mut ended: impl FnMut(u32, Ended) -> Result<bool, String>,
) -> Result<(), String> {
    let mut children = Children {
        games,
        waiting: todo.iter().copied().collect(),
        playing: Vec::new(),
        died: BTreeMap::new(),
    };
    let played = children.play(&limit, &mut ended);
    // On a failure the games still playing are stopped: no run is left to record them.
    for p in &mut children.playing {
        let _ = p.child.kill();
        let _ = p.child.wait();
    }
    played
}

impl<G: Games> Children<'_, G> {
    fn play(
        &mut self,
        limit: &impl Fn() -> usize,
        ended: &mut impl FnMut(u32, Ended) -> Result<bool, String>,
    ) -> Result<(), String> {
        let mut more = true;
        loop {
            if more {
                self.start(limit())?;
            }
            if self.playing.is_empty() && (!more || self.waiting.is_empty()) {
                return Ok(());
            }
            thread::sleep(POLL);
            let mut i = 0;
            while i < self.playing.len() {
                match self.look(i)? {
                    Some(status) => {
                        let p = self.playing.swap_remove(i);
                        if let Some(end) = self.ended(p.g, status)? {
                            more &= ended(p.g, end)?;
                        }
                    }
                    None => i += 1,
                }
            }
        }
    }

    /// Starts waiting games, in order, up to `limit` playing, passing over each whose lock
    /// another process holds.
    fn start(&mut self, limit: usize) -> Result<(), String> {
        let mut started = Vec::new();
        for &g in &self.waiting {
            if self.playing.len() >= limit {
                break;
            }
            // The lock is let go before the child takes it. No process of this run can take
            // it in between, since this one starts every game.
            match files::lock_file(&self.games.lock(g))? {
                Ok(lock) => drop(lock),
                Err(_) => continue,
            }
            let mut command = self.games.command(g);
            let child = command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
                .map_err(|e| format!("starting {}: {e}", command.get_program().display()))?;
            self.playing.push(Playing {
                g,
                child,
                len: self.log_len(g),
                since: Instant::now(),
            });
            started.push(g);
        }
        for g in started {
            self.waiting.remove(&g);
        }
        Ok(())
    }

    /// How the process of playing game `i` exited, killing it first if it has hung; none
    /// while it plays on.
    fn look(&mut self, i: usize) -> Result<Option<ExitStatus>, String> {
        let g = self.playing[i].g;
        let len = self.log_len(g);
        let key = self.games.key(g);
        let p = &mut self.playing[i];
        let at = |e: std::io::Error| format!("{key}: {e}");
        if let Some(status) = p.child.try_wait().map_err(at)? {
            return Ok(Some(status));
        }
        if len != p.len {
            (p.len, p.since) = (len, Instant::now());
            return Ok(None);
        }
        if p.since.elapsed() < HANG {
            return Ok(None);
        }
        eprintln!(
            "{key}: no decision in {} minutes, so it is stopped",
            HANG.as_secs() / 60
        );
        p.child.kill().map_err(at)?;
        Ok(Some(p.child.wait().map_err(at)?))
    }

    /// Takes the end of game `g`'s process with `status`: how the game ended if it finished
    /// or crashed for good, none if it is to be started again.
    fn ended(&mut self, g: u32, status: ExitStatus) -> Result<Option<Ended>, String> {
        let key = self.games.key(g);
        let code = |c: u8| status.code() == Some(i32::from(c));
        if code(FINISHED) {
            return Ok(Some(Ended::Finished));
        }
        // An orphan of an earlier run took the lock after this one looked.
        if code(BUSY) {
            self.waiting.insert(g);
            return Ok(None);
        }
        if code(UNPLAYABLE) {
            return Err(format!("{key}: the game could not be started ({status})"));
        }
        let lines = files::read::<Line>(&self.games.log(g))?.len();
        match self.died.insert(g, lines) {
            Some(before) if lines <= before => {
                eprintln!("{key} died twice at decision {lines}, so it is skipped");
                Ok(Some(Ended::Crashed(GameDecision(lines))))
            }
            _ => {
                eprintln!("{key} died at decision {lines} ({status}): playing it again");
                self.waiting.insert(g);
                Ok(None)
            }
        }
    }

    /// Game `g`'s log's length in bytes, 0 before it is written.
    fn log_len(&self, g: u32) -> u64 {
        fs::metadata(self.games.log(g)).map_or(0, |m| m.len())
    }
}
