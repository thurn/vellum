//! Turn-start checkpoint verification and recovery during replay ([`super::Game::from_replay`]).

use std::collections::VecDeque;

use serde_json::json;
use vellum_engine::GameTable;
use vellum_messages::Msg;
use vellum_protocol::prompt::MsgText;

use crate::SessionError;
use crate::checkpoint::Checkpoint;
use crate::journal;
use crate::replay::{Entry, FORMAT_VERSION, ReplayFile};

/// A checkpoint of the record that a replay reached, and what the replay says a rebuild from it
/// would lose where the record, written by an older build, says nothing.
type Reached<'a> = (&'a Checkpoint, Option<String>);

/// The record's turn-start checkpoints as a replay reaches them ([`super::Game::from_replay`]).
pub(super) struct Checks<'a> {
    /// Those not reached yet, in order: the board the record was rebuilt from, if it was, then
    /// those its log has.
    pub(super) ahead: VecDeque<&'a Checkpoint>,
    /// Those reached, in order.
    pub(super) reached: Vec<Reached<'a>>,
    /// The turns of those dropped unreached, in order.
    pub(super) missed: Vec<u16>,
}

impl<'a> Checks<'a> {
    pub(super) fn new(file: &'a ReplayFile) -> Checks<'a> {
        let mut logged = file
            .log
            .iter()
            .filter_map(|e| match e {
                Entry::Checkpoint(c) => Some(&**c),
                _ => None,
            })
            .peekable();
        // Resuming from a checkpoint records that same opening board in the new log.
        // It is one reached board, not a second turn that exact replay must reach again.
        if logged.peek().copied() == file.from.as_deref() {
            logged.next();
        }
        Checks {
            ahead: file.from.as_deref().into_iter().chain(logged).collect(),
            reached: Vec::new(),
            missed: Vec::new(),
        }
    }

    /// Checks the turn start that the latest advance recorded, if one began.
    pub(super) fn check_advance(
        &mut self,
        t: &GameTable,
        entries: &[Entry],
    ) -> Result<bool, SessionError> {
        let Some(board) = entries.iter().find_map(|entry| match entry {
            Entry::Checkpoint(board) => Some(board),
            _ => None,
        }) else {
            return Ok(false);
        };
        self.reached(t, board)?;
        Ok(true)
    }

    /// Checks `board`, the board a replay reached as a turn began, against the record's
    /// checkpoint of that turn, if it has one: where they differ, the replay has diverged.
    /// Checkpoints of earlier turns not reached are dropped; an undo past a turn's beginning
    /// begins it again, so a record may have two of a turn, which the replay reaches in turn.
    pub(super) fn reached(
        &mut self,
        t: &GameTable,
        board: &Checkpoint,
    ) -> Result<(), SessionError> {
        let time = board.elapsed_turns();
        while let Some(missed) = self.ahead.pop_front_if(|c| c.elapsed_turns() < time) {
            self.missed.push(missed.turn);
        }
        let Some(recorded) = self
            .ahead
            .front()
            .copied()
            .filter(|c| c.elapsed_turns() == time)
        else {
            return Ok(());
        };
        self.ahead.pop_front();
        let difference = recorded.difference(t, board);
        // A standalone board can be rebuilt directly. A checkpoint with subgame or restart history
        // can be recovered only if replay matched the recorded position.
        if difference.is_none() || (recorded.outer.is_none() && recorded.elapsed.is_none()) {
            let lost = recorded.lingering.as_ref().or(board.lingering.as_ref());
            self.reached.push((recorded, lost.cloned()));
        }
        match difference {
            None => Ok(()),
            Some(difference) => Err(SessionError::BadReplay {
                reason: Msg::error_replay_board_differs(i64::from(board.turn), difference.clone()),
            }),
        }
    }

    /// `file` rebuilt from the latest checkpoint the replay reached of turn `turn` or before,
    /// where the replay stopped for `reason` in turn `turn`: the board as that turn began, with
    /// no log yet. Fails with `reason` where there is none, or where something lasting past
    /// that turn's beginning off the board would be lost ([`Checkpoint::lingering`]).
    pub(super) fn rebuild(
        &self,
        file: &ReplayFile,
        turn: u16,
        reason: Msg,
    ) -> Result<(ReplayFile, bool), SessionError> {
        let Some((from, lingering)) = self
            .reached
            .iter()
            .rev()
            .find(|(c, _)| c.elapsed_turns() <= turn)
        else {
            return Err(SessionError::BadReplay { reason });
        };
        if from.outer.is_some() || from.elapsed.is_some() {
            let end = file.log.iter().position(|entry| {
                matches!(entry, Entry::Checkpoint(checkpoint) if std::ptr::eq(checkpoint.as_ref(), *from))
            }).ok_or_else(|| SessionError::BadReplay { reason: reason.clone() })?;
            let mut prefix = file.clone();
            prefix.log.truncate(end + 1);
            journal::warn(
                "replay",
                "replayed to an earlier checkpoint",
                json!({ "turn": from.turn, "reason": MsgText(&reason).to_string() }),
            );
            return Ok((prefix, true));
        }
        if let Some(lingering) = lingering {
            return Err(SessionError::BadReplay {
                reason: Msg::error_replay_no_rebuild(
                    reason,
                    i64::from(from.turn),
                    lingering.clone(),
                ),
            });
        }
        journal::warn(
            "replay",
            "rebuilt the game from a turn's beginning",
            json!({ "turn": from.turn, "reason": MsgText(&reason).to_string() }),
        );
        Ok((
            ReplayFile {
                format_version: FORMAT_VERSION,
                from: Some(Box::new((*from).clone())),
                log: Vec::new(),
                ..file.clone()
            },
            true,
        ))
    }
}
