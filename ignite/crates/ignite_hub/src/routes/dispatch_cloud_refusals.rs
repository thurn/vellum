//! How long automatic cloud dispatch keeps a ticket from an account whose container cannot
//! measure it.
//!
//! A container whose installed tools do not match a check's calibration gives its ticket back in
//! `ignite start`, and the next container of that account is made from the same image. On
//! 2026-12-29 one ticket went to ten containers in 58 minutes this way, while an account with
//! another image could have worked it. The release names the calibration, and an account that
//! names the same one twice in a row for a ticket waits before its next try. Every other account
//! and every fleet machine may take the ticket at once.
//!
//! The wait ends by itself, so a corrected image is found without anybody clearing anything: its
//! container passes, or reports a different mismatch, which starts a new count. A manual launch
//! ignores the wait. The refusals are the ticket's own metadata, so they say nothing about the
//! account's other tickets.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use ignite_core::ids::CloudSessionId;
use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::protocol::hub::Release;
use ignite_core::protocol::tickets::Ticket;
use ignite_core::time::Timestamp;

use super::cloud_work::account_of_reservation;
use super::machines::cloud::CLOUD_MACHINE_PREFIX;

/// The ticket metadata key holding the last [`Repeated`] refusal of each account.
const REFUSALS: &str = "cloud_refusals";

/// The waits after the second, the third, and the fourth or later identical refusal.
const WAITS_MINUTES: [u32; 3] = [30, 60, 120];

/// A refusal older than this no longer counts toward a repeat.
const REMEMBERED_SECONDS: f64 = 24.0 * 60.0 * 60.0;

/// The most of a container's text that the ticket keeps.
const MAX_CHARS: usize = 500;

/// One account's latest refusal of a ticket, and how many times in a row it was the same.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Repeated {
    incompatible: String,
    count: usize,
    at: Timestamp,
}

impl Repeated {
    fn wait_minutes(&self) -> Option<u32> {
        let repeats = self.count.checked_sub(2)?;
        Some(WAITS_MINUTES[repeats.min(WAITS_MINUTES.len() - 1)])
    }
}

/// A release's refusal, counted with the ones before it.
pub(super) struct Refusal {
    account: String,
    repeated: Repeated,
}

/// Each account's latest refusal. Metadata that cannot be read is no refusal, since a person
/// can edit it.
fn recorded(ticket: &Ticket) -> BTreeMap<String, Repeated> {
    ticket
        .metadata
        .get(REFUSALS)
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default()
}

/// The refusal that `release`, by the session holding `ticket`, reports, or `None` when a cloud
/// container's calibration is not why the ticket is given back.
pub(super) fn refused(
    conn: &Connection,
    ticket: &Ticket,
    release: &Release,
    now: Timestamp,
) -> rusqlite::Result<Option<Refusal>> {
    let (Some(incompatible), Some(session)) = (
        &release.incompatible,
        release.machine.as_str().strip_prefix(CLOUD_MACHINE_PREFIX),
    ) else {
        return Ok(None);
    };
    let incompatible: String = incompatible.chars().take(MAX_CHARS).collect();
    let claimed: Option<String> = conn.query_row(
        "SELECT provider FROM tickets WHERE id = ?1",
        [ticket.id.as_str()],
        |row| row.get(0),
    )?;
    let account = if CloudSessionId::new(session).is_ok_and(|id| id.is_codex_thread()) {
        CloudProvider::Codex.as_str().to_owned()
    } else {
        account_of_reservation(claimed.as_deref())
    };
    let before = recorded(ticket)
        .remove(&account)
        .filter(|last| {
            last.incompatible == incompatible && now.seconds_since(last.at) < REMEMBERED_SECONDS
        })
        .map_or(0, |last| last.count);
    Ok(Some(Refusal {
        account,
        repeated: Repeated {
            incompatible,
            count: before.saturating_add(1),
            at: now,
        },
    }))
}

impl Refusal {
    /// What the ticket's release comment says about the wait, if there is one.
    pub(super) fn describe(&self) -> Option<String> {
        self.repeated.wait_minutes().map(|minutes| {
            format!(
                "The {} cloud container refused this calibration {} times in a row, so automatic \
                 dispatch sends that account no session for this ticket for {minutes} minutes. \
                 Other accounts and fleet machines may take it now.",
                self.account, self.repeated.count
            )
        })
    }

    /// The metadata entry that records this refusal and keeps the other accounts' ones.
    pub(super) fn metadata(self, ticket: &Ticket) -> (String, Value) {
        let mut refusals = recorded(ticket);
        refusals.insert(self.account, self.repeated);
        (REFUSALS.to_owned(), json!(refusals))
    }
}

/// The accounts that wait at `now` before their next automatic session for `ticket`.
pub(super) fn cooling(ticket: &Ticket, now: Timestamp) -> Vec<String> {
    recorded(ticket)
        .into_iter()
        .filter(|(_, last)| {
            last.wait_minutes()
                .is_some_and(|minutes| now.seconds_since(last.at) < f64::from(minutes) * 60.0)
        })
        .map(|(account, _)| account)
        .collect()
}
