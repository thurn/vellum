//! Rewinding a game: its record cut back to an earlier decision or to the beginning of a turn,
//! and replayed from there ([`ReplayFile::rewound`], [`Game::rewound`],
//! [`crate::Sessions::rewind`]).
//!
//! A rewind sits outside the rules: no rule lets a player take back a game's past. It is the
//! tool for a game that cannot go on, such as one whose next answer sets off an engine panic,
//! which undo ([`Game::undo`]) cannot reach once the game's thread has died. A rewind only
//! shortens the choice log, so the rewound game replays exactly as the original played up to
//! that point. Asked to, it then gives the agents new seeds (`Entry::Reseed`) or chance a fresh
//! stream (`Entry::ChanceReset`), so that the game need not take the same path again.

use vellum_engine::rng::SplitMix64;
use vellum_messages::Msg;

use crate::SessionError;
use crate::protocol::{PlayerView, SessionId};
use crate::replay::{Entry, ReplayFile};

use super::Game;

/// Where a rewind goes back to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewindTo {
    /// Back before the human's latest `n` answers: the decision they answered `n` answers ago
    /// is open again. Zero rewinds nothing, which with [`Rewind::reroll`] or
    /// [`Rewind::reshuffle`] changes only what comes next.
    Decisions(u32),
    /// Back to the beginning of the latest turn numbered `n`, as its checkpoint recorded it.
    Turn(u16),
}

/// A rewind: where it goes back to, and what it changes from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rewind {
    pub to: RewindTo,
    /// Gives each agent a new seed from the rewound point (`Entry::Reseed`), so that it may
    /// choose differently than it did.
    pub reroll: bool,
    /// Gives the game's chance a new stream from the rewound point (`Entry::ChanceReset`), so
    /// that what no player has seen yet, such as the library's order, may come out
    /// differently.
    pub reshuffle: bool,
}

impl ReplayFile {
    /// This record cut back as `rewind` says, with the entries it asks for appended. Fails
    /// where the record has fewer of the human's answers than it asks to take back, or no
    /// checkpoint of the turn it names.
    pub fn rewound(&self, rewind: &Rewind) -> Result<ReplayFile, SessionError> {
        let mut file = match rewind.to {
            RewindTo::Decisions(n) => {
                let end = self.before_answers(n)?;
                let mut file = self.clone();
                file.log.truncate(end);
                file
            }
            RewindTo::Turn(turn) => self.at_turn_start(turn)?,
        };
        if rewind.reroll {
            // Mixed with prior reseeds and their seeds so that rerolling at one point again
            // gives other seeds even when the log is truncated to the same length.
            let mut prev = 0u64;
            let mut count = 0u64;
            for entry in &self.log {
                if let Entry::Reseed { seed, .. } = entry {
                    prev = prev.rotate_left(7) ^ seed;
                    count += 1;
                }
            }
            let salt = file.seed
                ^ (file.log.len() as u64).wrapping_shl(20)
                ^ count.wrapping_shl(40)
                ^ prev;
            for &(seat, _) in &self.agents {
                let seed = SplitMix64::new(salt ^ u64::from(seat)).next_u64();
                file.log.push(Entry::Reseed { seat, seed });
            }
            file.edited = true;
        }
        if rewind.reshuffle {
            // Mixed with prior chance resets and their seeds so repeated reshuffles at the
            // same turn diverge while remaining deterministic on replay.
            let mut prev = 0u64;
            let mut count = 0u64;
            for entry in &self.log {
                if let Entry::ChanceReset { seed } = entry {
                    prev = prev.rotate_left(7) ^ seed;
                    count += 1;
                }
            }
            let salt = file.seed
                ^ 0x517c_c1b7_2722_0a95
                ^ (file.log.len() as u64).wrapping_shl(20)
                ^ count.wrapping_shl(40)
                ^ prev;
            let mut seed = SplitMix64::new(salt).next_u64();
            if seed == 0 {
                seed = 1;
            }
            file.log.push(Entry::ChanceReset { seed });
            file.edited = true;
        }
        Ok(file)
    }

    /// The length of the log before the human's latest `n` answers.
    fn before_answers(&self, n: u32) -> Result<usize, SessionError> {
        if n == 0 {
            return Ok(self.log.len());
        }
        (self.log.iter().enumerate().rev())
            .filter(|(_, entry)| self.answered_by_human(entry))
            .nth(n as usize - 1)
            .map(|(index, _)| index)
            .ok_or_else(|| SessionError::BadReplay {
                reason: Msg::error_cause(format!(
                    "the record has fewer than {n} answers to take back"
                )),
            })
    }

    /// Whether `entry` is one the human made at a decision of theirs: an answer (a follow-up
    /// joined to the answer before it counts with that one), going on from a halt, passing
    /// on, a shortcut, an undo, a concession or an edit. In a game with no human, every answer
    /// counts.
    fn answered_by_human(&self, entry: &Entry) -> bool {
        match entry {
            Entry::Choice(chosen) => {
                let decider = chosen.what.as_ref().map(|w| w.decider.unwrap_or(w.player));
                !chosen.continuation
                    && (self.humans.is_empty()
                        || decider.is_none_or(|decider| self.humans.contains(&decider)))
            }
            Entry::Halt
            | Entry::PassOn { .. }
            | Entry::Shortcut(_)
            | Entry::Undo { .. }
            | Entry::Concede { .. }
            | Entry::Edit(_) => true,
            _ => false,
        }
    }

    /// Returns the number of human answers recorded in the choice log (each valid for
    /// `rewind decision 1..=count`).
    pub fn human_answer_count(&self) -> usize {
        self.log
            .iter()
            .filter(|entry| self.answered_by_human(entry))
            .count()
    }

    /// Returns the turn numbers that have checkpoints in this replay, in chronological order.
    pub fn turn_checkpoints(&self) -> Vec<u16> {
        let mut turns = Vec::new();
        if let Some(from) = &self.from {
            turns.push(from.turn);
        }
        for entry in &self.log {
            if let Entry::Checkpoint(cp) = entry {
                turns.push(cp.turn);
            }
        }
        turns
    }

    /// This record cut back to the beginning of the latest turn numbered `turn`.
    ///
    /// A standalone checkpoint (no subgame `outer`, no `elapsed` turn count across games, and no
    /// `lingering` off-board state) becomes [`ReplayFile::from`] with an empty log so replay
    /// starts directly from that turn's checkpoint. Otherwise, the prefix up to and including
    /// that checkpoint is kept so replay reaches it with full history intact.
    fn at_turn_start(&self, turn: u16) -> Result<ReplayFile, SessionError> {
        let logged = self.log.iter().rposition(
            |entry| matches!(entry, Entry::Checkpoint(checkpoint) if checkpoint.turn == turn),
        );
        match logged {
            Some(index) => {
                let Entry::Checkpoint(checkpoint) = &self.log[index] else {
                    unreachable!("matched a checkpoint");
                };
                if checkpoint.outer.is_none()
                    && checkpoint.elapsed.is_none()
                    && checkpoint.lingering.is_none()
                {
                    Ok(ReplayFile {
                        format_version: crate::replay::FORMAT_VERSION,
                        chooser: None,
                        from: Some(checkpoint.clone()),
                        log: Vec::new(),
                        ..self.clone()
                    })
                } else {
                    let mut file = self.clone();
                    file.log.truncate(index + 1);
                    Ok(file)
                }
            }
            None if self.from.as_ref().is_some_and(|from| from.turn == turn) => {
                let mut file = self.clone();
                file.log.clear();
                Ok(file)
            }
            None => Err(SessionError::BadReplay {
                reason: Msg::error_cause(format!("the record has no beginning of turn {turn}")),
            }),
        }
    }
}

impl Game {
    /// This game rewound as `rewind` says ([`ReplayFile::rewound`]), as a new game `session`
    /// replayed to where its cut record ends, with the view there. This game is left as it
    /// was.
    pub fn rewound(
        &self,
        rewind: &Rewind,
        session: SessionId,
    ) -> Result<(Game, PlayerView), SessionError> {
        let file = self.replay.rewound(rewind)?;
        let kept = self.shortcuts();
        Game::from_replay_keeping(self.table.cards(), &file, session, self.budget, |game| {
            game.keep_kept(kept);
        })
    }
}
