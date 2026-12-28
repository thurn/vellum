//! How handles are written to the local database and read back, and the endings it refused.
//!
//! When the disk is full the database refuses the row that says an operation finished, so the
//! row still says `running`. That ending is kept in memory until the database takes it, and
//! every read of a handle prefers it to the row. [`Handles::save_unsaved`] writes it later.
//! On 2026-12-26 a finished tip round stayed `running` this way, and tip verification waited
//! on it for nine minutes.

use ignite_core::ids::Handle;
use ignite_core::protocol::client::Reply;
use ignite_store::local::{handles as store, rows};

use super::{Entry, Handles, State, lock};

/// A finished handle's row that the database refused.
pub(super) struct Unsaved {
    row: rows::Handle,
    /// The row the database held then, if it could be read.
    replaced: Option<rows::Handle>,
}

impl Handles {
    /// Writes the endings that the database refused when their operations finished, as once a
    /// full disk has space again. An ending whose row something else has ended since is
    /// dropped. An error says how many
    /// endings the database refused again.
    pub fn save_unsaved(&self) -> Result<(), String> {
        // The state is locked before the database, as everywhere in `Handles`, and for the whole
        // pass, so that no handle is reopened between the choice of its row and the write.
        let mut state = lock(&self.state);
        let Some(db) = &self.db else {
            return Ok(());
        };
        let mut first = None;
        state.unsaved.retain(|handle, unsaved| {
            match store::save_ending(&lock(db), &unsaved.row, unsaved.replaced.as_ref()) {
                Ok(_) => {
                    eprintln!("ignite: saved how {handle} ended, which could not be saved before");
                    false
                }
                Err(error) => {
                    first.get_or_insert_with(|| error.to_string());
                    true
                }
            }
        });
        match first {
            None => Ok(()),
            Some(error) => Err(format!(
                "could not save how {} handle(s) ended: {error}",
                state.unsaved.len()
            )),
        }
    }

    /// Whether this daemon knows that `handle` finished, whatever its row says. False for one
    /// whose verb process wrote its reply but that nobody has handed on yet, which
    /// [`Handles::finished`] counts.
    pub(crate) fn ended_here(&self, handle: &Handle) -> bool {
        let state = lock(&self.state);
        !state.held.contains(handle)
            && (state.unsaved.contains_key(handle)
                || state
                    .replies
                    .get(handle)
                    .is_some_and(|entry| entry.reply.is_some()))
    }

    /// The row of `handle`: its ending that is not saved yet, or else what the database holds.
    pub(super) fn row(&self, state: &State, handle: &Handle) -> Option<rows::Handle> {
        match state.unsaved.get(handle) {
            Some(unsaved) => Some(unsaved.row.clone()),
            None => self.stored(handle),
        }
    }

    /// Writes that `handle` ended as `how` with `reply`, or keeps that in memory when the
    /// database refuses it.
    pub(super) fn save_ended(&self, state: &mut State, handle: &Handle, reply: &Reply, how: &str) {
        if self.db.is_none() {
            return;
        }
        let now = self.clock.now().to_string();
        let replaced = self.stored(handle);
        // The database can lack a handle it refused at its creation, or fail to be read.
        let Some(mut row) = replaced.clone().or_else(|| {
            let entry = state.replies.get(handle)?;
            Some(unread_row(handle, entry, &now))
        }) else {
            return;
        };
        if row.state == "running" || row.finished_at.is_none() {
            row.finished_at = Some(now);
        }
        how.clone_into(&mut row.state);
        row.exit = Some(i64::from(reply.exit.code()));
        row.reply = serde_json::to_string(reply).ok();
        if self.save(&row) {
            state.unsaved.remove(handle);
        } else {
            state
                .unsaved
                .insert(handle.clone(), Unsaved { row, replaced });
        }
    }

    pub(super) fn stored(&self, handle: &Handle) -> Option<rows::Handle> {
        let db = self.db.as_ref()?;
        store::get(&lock(db), handle.as_str()).ok()?
    }

    /// Writes `row`, if there is a database. False when the database refused it.
    pub(super) fn save(&self, row: &rows::Handle) -> bool {
        if let Some(db) = &self.db
            && let Err(error) = store::upsert(&lock(db), row)
        {
            // The handle still works from memory; only a restart would forget it.
            eprintln!("ignite: could not save handle {}: {error}", row.id);
            return false;
        }
        true
    }
}

/// The row of a handle that only memory knows. When it started was not kept.
fn unread_row(handle: &Handle, entry: &Entry, now: &str) -> rows::Handle {
    rows::Handle {
        id: handle.to_string(),
        verb: entry.verb.clone(),
        session: entry.session.as_ref().map(ToString::to_string),
        tree: entry.tree.as_ref().map(ToString::to_string),
        state: "running".to_owned(),
        exit: None,
        reply: None,
        started_at: now.to_owned(),
        finished_at: None,
        pid: None,
        executable: None,
        protocol: None,
    }
}
