//! Faults of one machine, and tickets that no machine can take.
//!
//! - When a pass replaces another machine's failure on the same operating system,
//!   [`disagreement`] files a P1 ticket pinned to the machine that failed.
//! - [`unassignable`] reports live tickets pinned to an unregistered machine or unknown provider.
//!   A pin to [`CLOUD_MACHINE`], the pseudo-machine that cloud sessions serve, is known while the
//!   fleet settings let any cloud session start.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::pins::machine_label;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::{fleet, fleet_settings, pins, shared_reads};

use super::filing::{self, Author, Filed, Filing};
use super::signature::Signature;
use crate::routes::dispatch::CLOUD_MACHINE;

/// A machine's registered name, or its ID when it never registered.
pub fn name(conn: &Connection, machine: &str) -> Result<String> {
    let name: Option<String> = conn
        .query_row(
            "SELECT name FROM machines WHERE id = ?1",
            params![machine],
            |row| row.get(0),
        )
        .optional()?;
    Ok(name.unwrap_or_else(|| machine.to_owned()))
}

/// A cached failure that another machine then passed.
#[derive(Clone, Debug)]
pub struct Disagreement<'a> {
    pub key: &'a ResultKey,
    /// The machine whose failure was replaced.
    pub failed_on: &'a str,
    /// Where that machine saved the failure's output, if it said.
    pub failed_output: Option<&'a str>,
    pub passed_on: &'a str,
}

/// A portable check shares a cache key across operating systems. A pass on macOS can
/// replace a Linux failure even when the source is missing Linux build settings. Only
/// investigate the failing machine when both machines report the same operating system.
/// Repeats on the same machine comment on its open ticket.
pub fn disagreement(
    conn: &mut Connection,
    author: Author,
    seen: &Disagreement,
    now: Timestamp,
) -> Result<Option<Filed>> {
    let Some((failed, failed_os)) = fleet::name_and_os_of(conn, seen.failed_on)? else {
        return Ok(None);
    };
    let Some((passed, passed_os)) = fleet::name_and_os_of(conn, seen.passed_on)? else {
        return Ok(None);
    };
    if failed_os != passed_os {
        return Ok(None);
    }
    let check = seen.key.check.as_str();
    let output = seen.failed_output.map_or(String::new(), |path| {
        format!(" Its output was saved at {path} on {failed}.")
    });
    let body = format!(
        "{check} failed on {failed} ({}) and then passed on {passed} ({}) on the same inputs \
         (input hash {}). Both machines run {failed_os}. The pass replaced the failure in \
         the result cache.{output} Check whether the failure still occurs on {failed} and \
         investigate local causes such as low disk space, a stale cache or a broken tool.",
        seen.failed_on, seen.passed_on, seen.key.hash
    );
    let filing = Filing {
        signature: Signature::of_subject(seen.failed_on, "disagreement"),
        evidence: format!("{check}@{}", seen.key.hash),
        fields: TicketFields {
            title: Some(format!("Investigate check failures on {failed}")),
            body: Some(body),
            ticket_type: Some(TicketType::Bug),
            priority: Some(1),
            labels: Some(vec!["machine".to_owned(), machine_label(&failed)]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: false,
        person: false,
        any_machine: false,
    };
    filing::file(conn, author, &filing, now).map(Some)
}

/// The live tickets that carry a machine or provider label, or are below a ticket that does.
fn pinned(conn: &Connection) -> Result<Vec<String>> {
    // Walks up from each live ticket rather than down from every pinned ticket, closed ones
    // included.
    let mut select = conn.prepare(
        r#"WITH RECURSIVE chain(start, id, depth) AS (
            SELECT id, id, 0 FROM tickets WHERE status != 'closed'
            UNION ALL
            SELECT c.start, t.parent, c.depth + 1 FROM chain c JOIN tickets t ON t.id = c.id
            WHERE t.parent IS NOT NULL AND c.depth < 10000
         )
         SELECT DISTINCT c.start FROM chain c JOIN tickets t ON t.id = c.id
         WHERE t.labels LIKE '%"machine:%' OR t.labels LIKE '%"provider:%'
         ORDER BY c.start"#,
    )?;
    let ids = select.query_map([], |row| row.get(0))?;
    Ok(ids.collect::<rusqlite::Result<_>>()?)
}

/// Every live ticket with an unknown machine or provider pin, ordered by ticket.
pub fn unassignable(conn: &Connection) -> Result<Vec<(String, String)>> {
    let machines = fleet::machines(conn)?;
    let settings = fleet_settings::settings(conn)?;
    let cloud = settings.cloud.unwrap_or_default();
    let cloud_starts = (cloud.enabled && cloud.max_sessions > 0) || cloud.codex_sessions > 0;
    let providers: BTreeSet<String> = settings
        .providers
        .into_keys()
        .chain(machines.iter().flat_map(|machine| {
            serde_json::from_str::<Vec<String>>(&machine.cli_apps).unwrap_or_default()
        }))
        .map(|provider| provider.to_ascii_lowercase())
        .collect();
    let ids = shared_reads::kept(conn, "pinned tickets", pinned)?;
    let mut stranded = Vec::new();
    for id in ids.iter() {
        let pins = pins::of(conn, id)?;
        let mut reasons = Vec::new();
        if let Some(machine) = &pins.machine
            && machine.eq_ignore_ascii_case(CLOUD_MACHINE)
        {
            if !cloud_starts {
                reasons.push(format!(
                    "pinned to {machine}, and the fleet settings start no cloud session"
                ));
            }
        } else if let Some(machine) = pins.machine
            && !machines
                .iter()
                .any(|entry| entry.name.eq_ignore_ascii_case(&machine))
        {
            reasons.push(format!(
                "pinned to {machine}, which is not a registered machine"
            ));
        }
        if let Some(provider) = pins.provider
            && !providers.contains(&provider.to_ascii_lowercase())
        {
            reasons.push(format!(
                "pinned to {provider}, which is not a known provider"
            ));
        }
        if !reasons.is_empty() {
            stranded.push((id.clone(), reasons.join("; ")));
        }
    }
    Ok(stranded)
}
