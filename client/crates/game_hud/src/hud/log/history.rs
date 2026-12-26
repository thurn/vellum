//! The session narration as its views arrive, including the history an undo rewinds.

use std::collections::{BTreeMap, BTreeSet};

use game_table::words::Words;
use vellum_protocol::protocol::{ObjectId, PlayerView, Status};

use super::lines::opening_antes;
use super::{LogLine, Names, learn_names, log_lines};

/// The log keeps this many entries.
const LOG_LENGTH: usize = 200;

/// One entry of the log: a line, numbered from 0 over the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub key: u32,
    pub line: LogLine,
    /// How many earlier lines of the game said the same words, including lines the log has
    /// since dropped. A row is named with this count, so that trimming the oldest entries
    /// never renames the rows that stay.
    pub before: usize,
}

/// A game's log as its views arrive, and what keeps it: the web's `Logged`.
#[derive(Clone, Debug, Default)]
pub struct Logged {
    /// What has happened in the game so far, oldest first.
    log: Vec<LogEntry>,
    /// For each decision, by how many of the player's answers stand before it
    /// (`DecisionView::undo_depth`), the key of the last entry before it: an undo back to that
    /// decision goes back to there. None for a decision shown before the log saw it.
    marks: Vec<Option<u32>>,
    /// How many keys have been given: keys only grow, past entries an undo took back too.
    keys: u32,
    names: Names,
    /// The cards whose opening ante has its line: every view before the first turn shows them.
    anted: BTreeSet<ObjectId>,
    /// For each text, how many of its lines the log has dropped from its start.
    dropped: BTreeMap<String, usize>,
}

impl Logged {
    /// What has happened in the game so far, oldest first.
    #[must_use]
    pub fn entries(&self) -> &[LogEntry] {
        &self.log
    }

    /// Adds what `view` says happened, as the web's `logged` does for one view: an undone view
    /// first takes back what happened since the decision it asks again.
    pub fn take(&mut self, view: &PlayerView, words: &Words) {
        let decision = match &view.status {
            Status::Deciding { decision } => Some(decision),
            _ => None,
        };
        if let Some(decision) = decision.filter(|_| view.undone)
            && let Some(&Some(kept)) = self.marks.get(depth(decision.undo_depth))
        {
            self.log.retain(|entry| entry.key <= kept);
        }
        learn_names(&mut self.names, view);
        // A later game's opening, such as a subgame's, antes again.
        if view.turn.number != 0 {
            self.anted.clear();
        }
        for (slot, line) in opening_antes(view, &self.names, words) {
            if self.anted.insert(slot) {
                self.push(line);
            }
        }
        for line in log_lines(view, &self.names, words) {
            self.push(line);
        }
        if let Some(decision) = decision {
            let at = depth(decision.undo_depth);
            self.marks.truncate(at);
            self.marks.resize(at + 1, None);
            self.marks[at] = self.keys.checked_sub(1);
        }
        self.trim();
    }

    /// Drops the oldest entries past `LOG_LENGTH`, remembering how many lines of each text went.
    fn trim(&mut self) {
        let excess = self.log.len().saturating_sub(LOG_LENGTH);
        for entry in self.log.drain(..excess) {
            *self.dropped.entry(entry.line.text).or_default() += 1;
        }
    }

    /// Adds `line` as the newest entry, counting the lines before it that say the same words.
    fn push(&mut self, line: LogLine) {
        let before = match self
            .log
            .iter()
            .rev()
            .find(|entry| entry.line.text == line.text)
        {
            Some(earlier) => earlier.before + 1,
            None => self.dropped.get(&line.text).copied().unwrap_or(0),
        };
        self.log.push(LogEntry {
            key: self.keys,
            line,
            before,
        });
        self.keys += 1;
    }
}

fn depth(undo_depth: u32) -> usize {
    usize::try_from(undo_depth).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::log::LogKind;
    use vellum_protocol::protocol::Side;

    fn line(text: &str) -> LogLine {
        LogLine {
            kind: LogKind::Action,
            side: Side::YOU,
            text: text.to_owned(),
            library_choice: None,
            scry: false,
        }
    }

    /// Dropping the oldest entries must not change the count a surviving entry carries, because
    /// the count names its row and a renamed row is matched to a different entry's row, which
    /// then slides across its neighbors.
    #[test]
    fn trimming_the_log_keeps_the_count_of_each_entry() {
        let mut logged = Logged::default();
        for at in 0..LOG_LENGTH + 50 {
            logged.push(line(if at % 2 == 0 { "cast" } else { "resolved" }));
            logged.trim();
        }
        let counts: Vec<(u32, usize)> =
            logged.entries().iter().map(|e| (e.key, e.before)).collect();
        assert!(
            counts
                .iter()
                .all(|&(key, before)| before == key as usize / 2)
        );
    }

    /// Every view before the first turn shows the anted cards, and the log says each once.
    #[test]
    fn an_opening_ante_is_logged_once() {
        let mut builder = vellum_protocol::testing::ViewBuilder::new();
        builder.card(
            vellum_protocol::protocol::ZoneName::Ante,
            Side::YOU,
            "Forest",
        );
        let mut view = builder.build();
        view.turn.number = 0;
        let mut logged = Logged::default();
        logged.take(&view, &Words::english());
        logged.take(&view, &Words::english());
        let text: Vec<&str> = logged
            .entries()
            .iter()
            .map(|e| e.line.text.as_str())
            .collect();
        assert_eq!(text, ["You ante Forest"]);
    }
}
