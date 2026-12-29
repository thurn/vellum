//! Exploration findings share P2 tickets while they wait unclaimed. Each report keeps
//! its own check, commit, replay command, and output so a worker can investigate each one.
//! Findings reported after `master` advances or while `master` lags behind `staging` are
//! still filed with their original commit and replay so confirmed failures keep an owner;
//! each ticket requires reproducing the finding on the current commit before changing
//! product behavior. A finding [`STALE_LANDINGS`] or more landed commits behind `master` files
//! nothing once its family has a ticket. Nor does one whose family waits on a ticket that already
//! holds as many findings as a ticket takes ([`filing::Change::Full`]): the hub counts it in
//! `dropped_finds`, and a fault that outlasts that ticket is found again by a later batch.
//!
//! Not every close with nothing to land means the alert was wrong. On 2026-12-17 a
//! `client-autoplay-explore` seed at f7f42f85, then the newest `master`, ended in a soft lock
//! with only a settings dropdown's items pressable. The worker replayed it 77 commits later,
//! where the seed's random walk took another path and passed, and closed the ticket though it
//! named a likely cause in the autoplay completer. The alert was right and the worker was
//! wrong, so the acceptance text now says that a passing replay on a newer commit is no
//! evidence of a fix, and asks for a replay at the finding's commit.
//!
//! A finding at a commit where a worker already holds a ticket of the same family, one that is
//! in progress or closed and has a sighting at that commit, files nothing, whatever its fault.
//! That worker replays on a newer commit than the finding's, so a second ticket only asks the
//! next worker to repeat the replay. A fault that survives into a newer commit is found again by
//! a later batch, which runs at a newer commit, and that finding files a ticket.
//!
//! Until 2026-12-17 this held only for a finding with the same fault (its
//! [`Signature::of_finding`]). Workers then closed three `client-autoplay-explore` tickets in a
//! row with nothing to land. Between 8:44 PM and 10:43 PM Pacific on 2026-12-17, `master`
//! stayed at 0d1ac705df while `staging` moved on, so every batch ran at that commit and four
//! tickets were filed from it. The first one's worker landed the fix for its fault (a scry
//! pill drawn over the opponent's life change). The other three held more seeds of that fault
//! and of a soft lock that another ticket fixed meanwhile, but each seed's output differed (a
//! layout overlap names the cards that overlap), so their signatures differed. Their workers
//! replayed every seed on `staging`, saw them pass and closed the tickets. The reports were
//! right about their commit, but the tickets had nothing left to do. On 2026-12-17 the same
//! happened at 85f116aa: a second ticket at that commit was closed as a duplicate of the
//! first. Between 3 PM on 2026-12-16 and 1 AM on 2026-12-17, nightly runs pinned to one commit
//! filed eight tickets, and four of them were closed with nothing to land for the same reason.
//!
//! A finding the reporting machine played again at a newer verified commit, where it passed,
//! files nothing ([`report`]). In the 24 hours to 2:30 PM on 2026-12-18, 7 of the 8
//! `client-autoplay-explore` tickets closed with nothing landed, and 23 of 42 in the week before.
//! Each was claimed within minutes of filing, but its finding came from a cloud batch that had
//! run at a commit 77 to 141 commits behind `master`. The workers replayed the seed at the newest
//! commit, saw it pass, and closed the ticket. So a nightly batch now replays each failing check
//! at the remote `master` before it reports, when `master` has moved past the batch's commit
//! (`ignite_daemon`'s `idle::scheduled::recheck`), and the hub records each finding it drops in
//! `dropped_finds`, so the drops can be counted. A seeded random run can take another path at a
//! newer commit and pass while its fault remains. Such a fault is found again by a later batch at
//! a newer commit, which the same argument accepts for [`STALE_LANDINGS`].
//!
//! Most stale findings came from nightly batches that all ran at the commit the night was
//! filed with, hours behind `master`: workers rebuilt the current commit, saw the failure was
//! already fixed and closed the ticket with nothing to do. The hub now gives each nightly
//! exploration batch the newest promoted commit (`audits::nightly::claim`), so a finding is
//! at most one batch behind.

use rusqlite::{Connection, OptionalExtension};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::needs::NEEDS_PREFIX;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{ExplorationFind, Recheck};
use ignite_core::protocol::tickets::{Dependency, Ticket, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::audits::nightly;

use crate::routes::dispatch::{Routing, finding_route, serial_families};

use super::filing::{self, Author, Filed, Filing};
use super::regressions::OUTPUT_LINES;
use super::signature::Signature;
use super::{tail, tail_bytes};

/// A finding at a commit that `master` has since moved this many landed commits past files no
/// new ticket while the family has an earlier one to answer with. About 280 commits land on a
/// working day, so this is most of a working day of changes.
///
/// On 2026-12-17 a native sweep of `client-corpus` stayed assigned to 85f116aa, the `master`
/// commit when it was scheduled, through its retries, and reported an orb jump about ten hours
/// later, when `master` had moved 205 landed commits past it. Its worker started 286 commits
/// past it, saw the check pass, and closed the ticket with nothing to land: several landed
/// fixes to orb placement had removed the fault. The report was right about its commit, but a
/// fault that old has usually been fixed, and one that survives is found again: a sweep that
/// reports is next assigned the newest `master`, and every exploration batch runs at it.
pub(super) const STALE_LANDINGS: u32 = 100;

/// The most bytes of a finding's output a ticket holds. [`OUTPUT_LINES`] limits the lines, not how
/// long each one is.
const OUTPUT_BYTES: usize = 16 * 1024;

/// Files `find` as [`find`] does, unless the reporting machine played it again at a newer commit
/// and it passed there. Such a finding files nothing: it is recorded in `dropped_finds` with its
/// reason, and `None` is returned.
pub fn report(
    conn: &mut Connection,
    author: Author,
    found: &ExplorationFind,
    now: Timestamp,
) -> Result<Option<Filed>> {
    if let Some(Recheck {
        commit,
        outcome: Outcome::Pass,
    }) = &found.recheck
    {
        let reason = format!(
            "failed at {} and passed when played again at {commit}",
            found.commit
        );
        drop_find(conn, found, commit, reason, now)?;
        return Ok(None);
    }
    find(conn, author, found, now).map(Some)
}

/// Records in `dropped_finds` that `found`, last played at `newest`, files nothing.
fn drop_find(
    conn: &Connection,
    found: &ExplorationFind,
    newest: &Commit,
    reason: String,
    now: Timestamp,
) -> Result<()> {
    ignite_store::hub::findings::drop_find(
        conn,
        &ignite_store::hub::rows::DroppedFind {
            check_name: found.check.as_str().to_owned(),
            family: found.check.family().to_owned(),
            commit_sha: found.commit.as_str().to_owned(),
            recheck_commit: newest.as_str().to_owned(),
            machine: found.machine.as_str().to_owned(),
            reason,
            dropped_at: now.to_string(),
        },
    )
}

/// Files `find` in its family's ticket, whatever its recheck says.
pub fn find(
    conn: &mut Connection,
    author: Author,
    find: &ExplorationFind,
    now: Timestamp,
) -> Result<Filed> {
    let check = find.check.as_str();
    let family = find.check.family();
    let family_label = format!("found-by:{family}");
    let mut note = stale_note(conn, &find.commit, now)?.unwrap_or_default();
    if let Some(Recheck {
        commit,
        outcome: Outcome::Fail,
    }) = &find.recheck
    {
        note = format!("{note}It failed again when played at the newer commit {commit}.\n\n");
    }
    let body = format!(
        "The exploration check {check} failed at commit {} on {}.\n\n\
         {note}\
         replay: {}\n\n\
         output (last {OUTPUT_LINES} lines):\n{}",
        find.commit,
        find.host,
        find.replay,
        tail_bytes(&tail(&find.output, OUTPUT_LINES), OUTPUT_BYTES)
    );
    let signature = Signature::of_finding(family, &find.output, &find.host);
    let held = match claimed_at_commit(conn, &family_label, &find.commit)? {
        Some(ticket) => Some(ticket),
        None if landings_since(conn, &find.commit)? >= STALE_LANDINGS => {
            newest_for_family(conn, &family_label)?
        }
        None => None,
    };
    if let Some(ticket) = held {
        return Ok(Filed {
            ticket,
            change: filing::Change::Unchanged,
        });
    }
    let (needs, needs_os) = route(conn, family)?;
    let deps = in_progress_for_family(conn, &family_label)?;
    // Two runs of a check on one commit can fail in different ways.
    let evidence = format!("{}:{}@{}", signature.key(), find.replay, find.commit);
    let filing = Filing {
        signature,
        evidence,
        fields: TicketFields {
            metadata: Some(
                [(
                    "exploration".to_owned(),
                    serde_json::json!({"commit": find.commit}),
                )]
                .into(),
            ),
            title: Some(format!("Investigate {family} findings")),
            body: Some(body),
            acceptance: Some(
                "Review the finding in the description and each report in the comments. \
                 Reproduce each finding on the current commit before changing product behavior, \
                 and record which findings reproduce, what was fixed, and any follow-up needed. \
                 A seeded random run takes another path once the code changes, so a replay that \
                 passes on the current commit does not show that its fault was fixed. When one \
                 passes, check out the finding's commit, build and replay it there. If it fails \
                 there, find its cause and, while the current code still has that cause, fix it \
                 with a regression case. Close a finding as fixed only by naming the commit that \
                 removed its cause. \
                 When a product defect is confirmed, add its smallest regression case and put \
                 that case's full check name in ticket metadata under minimized_reproducer. \
                 The replay line runs the family's command and builds nothing, so first build \
                 what the family needs in your tree, or the replay tests an old build."
                    .to_owned(),
            ),
            ticket_type: Some(TicketType::Bug),
            priority: Some(2),
            labels: Some(std::iter::once(family_label).chain(needs).collect()),
            needs_os: needs_os.map(Some),
            ..TicketFields::default()
        },
        deps,
        released: false,
        person: false,
        // A finding is a fact about a commit, and its replay runs on any machine that runs the
        // family. Until 2026-12-14 every finding was pinned to the Mac whose nightly job found
        // it, so it waited for that Mac's build slots while other machines sat idle.
        any_machine: true,
    };
    let filed = filing::file(conn, author, &filing, now)?;
    if filed.change == filing::Change::Full {
        let newest = find.recheck.as_ref().map_or(&find.commit, |r| &r.commit);
        let reason = format!(
            "{} already holds as many findings as it takes",
            filed.ticket
        );
        drop_find(conn, find, newest, reason, now)?;
        return Ok(filed);
    }
    if ignite_store::hub::audits::policy(conn)?.enabled() {
        ignite_store::hub::findings::discovered(conn, &filed.ticket, &find.check, now)?;
    }
    Ok(filed)
}

/// Returns a note for the report body when `promoted_commits` has already advanced past
/// `commit`, when `master` is lagging behind `staging` by at least
/// [`super::master_lag::MASTER_LAG_SECONDS`], or both. Findings are still filed so confirmed
/// failures keep an owner, while reminding the investigator to reproduce on the current
/// commit before changing product behavior.
fn stale_note(conn: &Connection, commit: &Commit, now: Timestamp) -> Result<Option<String>> {
    let latest: Option<String> = conn
        .query_row(
            "SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let superseded = latest.filter(|sha| sha != commit.as_str());
    let lagging = super::justiciar::master_lagging(conn, now)?;
    let reason = match (superseded, lagging) {
        (Some(latest), true) => format!(
            "master had already advanced to {latest} and was lagging behind staging when this finding was reported"
        ),
        (Some(latest), false) => {
            format!("master had already advanced to {latest} when this finding was reported")
        }
        (None, true) => {
            "master was lagging behind staging when this finding was reported".to_owned()
        }
        (None, false) => return Ok(None),
    };
    Ok(Some(format!(
        "Note: {reason}; reproduce this check on the current commit before changing product behavior.\n\n"
    )))
}

/// The newest exploration ticket of the family that a worker has claimed (in progress or closed)
/// and that holds a sighting at `commit`. Evidence is `<key>:<replay>@<commit>`, and the commit
/// is hexadecimal, so it holds no `LIKE` wildcard.
fn claimed_at_commit(
    conn: &Connection,
    family_label: &str,
    commit: &Commit,
) -> Result<Option<String>> {
    Ok(conn
        .prepare_cached(
            "SELECT id FROM tickets
             WHERE status IN ('in_progress', 'closed')
               AND json_extract(metadata, '$.ignite_fault.category') = 'found'
               AND EXISTS (SELECT 1 FROM json_each(labels) WHERE value = ?1)
               AND EXISTS (SELECT 1 FROM json_each(metadata, '$.ignite_sightings')
                           WHERE value LIKE '%@' || ?2)
             ORDER BY created_at DESC, id DESC
             LIMIT 1",
        )?
        .query_row(rusqlite::params![family_label, commit.as_str()], |row| {
            row.get(0)
        })
        .optional()?)
}

/// How many landed commits `master` gained after it was promoted to `commit`: zero for the
/// newest promoted commit, and for a commit the hub never promoted.
fn landings_since(conn: &Connection, commit: &Commit) -> Result<u32> {
    Ok(conn
        .prepare_cached(
            "SELECT count(*) FROM promoted_commits
             WHERE promoted_at > (SELECT max(promoted_at) FROM promoted_commits
                                  WHERE prefix_sha = ?1)",
        )?
        .query_row([commit.as_str()], |row| row.get(0))?)
}

/// The newest exploration ticket of the family, whatever its status. A stale finding files
/// nothing and is answered with it, since `/finds` replies with a ticket.
fn newest_for_family(conn: &Connection, family_label: &str) -> Result<Option<String>> {
    Ok(conn
        .prepare_cached(
            "SELECT id FROM tickets
             WHERE json_extract(metadata, '$.ignite_fault.category') = 'found'
               AND EXISTS (SELECT 1 FROM json_each(labels) WHERE value = ?1)
             ORDER BY created_at DESC, id DESC
             LIMIT 1",
        )?
        .query_row([family_label], |row| row.get(0))
        .optional()?)
}

/// Active (`in_progress`) exploration tickets for the same family. A new batch ticket created
/// while a worker is already investigating `family_label` depends on them so it stays unclaimed
/// and absorbs subsequent findings until the active investigation finishes, instead of letting
/// several workers race on the same family's failures in parallel.
fn in_progress_for_family(conn: &Connection, family_label: &str) -> Result<Vec<Dependency>> {
    let mut select = conn.prepare_cached(
        "SELECT id FROM tickets
         WHERE status = 'in_progress'
           AND json_extract(metadata, '$.ignite_fault.category') = 'found'
           AND EXISTS (SELECT 1 FROM json_each(labels) WHERE value = ?1)
         ORDER BY created_at ASC, id ASC",
    )?;
    let ids = select
        .query_map([family_label], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids
        .into_iter()
        .map(|on| Dependency { on, kind: None })
        .collect())
}

/// Where a finding of `family` can be worked: a `needs:` label for each shared resource its
/// checks hold that is also a declared capability (the built oracles, say), and the one
/// operating system it runs on when it names exactly one. A family the hub has no declaration
/// for goes anywhere.
fn route(conn: &Connection, family: &str) -> Result<(Vec<String>, Option<Os>)> {
    let Some(route) = finding_route(conn, family)? else {
        return Ok((Vec::new(), None));
    };
    let capabilities = Routing::load(conn)?.capabilities.names;
    let needs = route
        .resources
        .iter()
        .filter(|resource| capabilities.contains_key(*resource))
        .map(|resource| format!("{NEEDS_PREFIX}{resource}"))
        .collect();
    Ok((needs, route.platforms.only()))
}

pub(crate) const CLOUD_PIN: &str = "machine:cloud";

fn nightly_route(conn: &Connection, family: &str) -> Result<(Vec<String>, Option<Os>)> {
    let (mut needs, os) = route(conn, family)?;
    needs.push(format!("check:{family}"));
    Ok((needs, os))
}

/// A failed first turn used to strand the night on the cloud. Open it to the same
/// workers as a night filed while the cloud was unavailable, including cloud retries.
pub(crate) fn retry_route(
    conn: &Connection,
    ticket: &Ticket,
    now: Timestamp,
) -> Result<Option<(Vec<String>, Option<Os>)>> {
    if ticket.created_by != super::schedules::SCHEDULE.actor
        || !ticket.metadata.contains_key("nightly_audit")
        || !ticket.labels.iter().any(|label| label == CLOUD_PIN)
    {
        return Ok(None);
    }
    let Some(family) = nightly::retry_family(conn, &ticket.id, now)? else {
        return Ok(None);
    };
    // A pin added later or restored after removal belongs to the operator.
    let history = ignite_store::hub::tickets::history(conn, ticket.id.as_str())?;
    if history.is_empty()
        || history
            .iter()
            .filter_map(|event| event.change.get("labels"))
            .any(|pair| {
                !pair[1]
                    .as_array()
                    .is_some_and(|labels| labels.iter().any(|label| label == CLOUD_PIN))
            })
    {
        return Ok(None);
    }
    let (labels, os) = nightly_route(conn, &family)?;
    if ticket.needs_os.is_some() && os.is_some() && ticket.needs_os != os {
        return Ok(None);
    }
    Ok(Some((labels, os)))
}

#[cfg(test)]
mod tests;

/// Prefer the cloud. When it cannot take work, ordinary dispatch finds a worker with
/// room to run the family on the same nightly allocation.
pub(super) fn schedule(conn: &mut Connection, now: Timestamp, offset: i32) -> Result<Vec<String>> {
    use super::schedules::SCHEDULE;
    use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
    use ignite_store::hub::batch::{self, BatchOutcome};

    let mut filed = Vec::new();
    let serial = serial_families(conn)?;
    for offer in nightly::offers(conn, now, offset, &serial)? {
        let family = &offer.family;
        let (mut labels, needs_os) = if offer.cloud {
            (vec![CLOUD_PIN.to_owned()], None)
        } else {
            nightly_route(conn, family)?
        };
        labels.extend(["tier:light".to_owned(), "audit".to_owned()]);
        let kind = if offer.matrix {
            "matrix"
        } else {
            "exploration"
        };
        let (continuation, closing) = if offer.cloud && !offer.matrix {
            (
                "If it stops after about 75 minutes and says to continue, or stops because the hub did not answer, run the same command again while it fits in the time left in your two-hour cloud turn. The allocation stays open until 6:00 AM Pacific.\n\n\
                 If the next invocation would exceed your turn and you have new results, keep the audit instructions and update this same ticket's body with `ignite ticket update <ticket> --body-file <file>` before running `ignite release -m \"<note>\"`. \
                 Record cumulative charged and executed CPU seconds, batches with a result, failures, and the count and wall time of assignments that started with saved checks. \
                 Include the bounded timeout examples from the command summaries. Identify which invocations are already included in the totals. \
                 The next worker runs the command with the same ticket ID and adds only new results. If you must release without new results, give the reason in the release note.",
                "Keep the tree clean and make no code changes. On completion or expiry, close the ticket with the cumulative executed CPU, failures and any shortfall with its reason.",
            )
        } else {
            (
                "If it stops after about 75 minutes and says to continue, run the same command again until it finishes. If it stops because the hub did not answer, run it again too: the allocation stays open until 6:00 AM Pacific.",
                "Keep the tree clean, make no code changes and close the ticket with the executed CPU, the failures and any shortfall with its reason.",
            )
        };
        let diagnostics = if offer.matrix {
            ""
        } else {
            " In the closing note, add up the count and wall time of assignments that started with saved checks across all continuations. Include the bounded timeout examples from the command summaries."
        };
        let fields = TicketFields {
            title: Some(format!("Run the nightly {family} {kind} for {}",offer.night)),
            body: Some(format!(
                "Run `ignite audit --nightly <ticket>` with this ticket's own ID in its leased tree. It checks out verified commit {} (an exploration moves each batch to the newest promoted commit) and accounts for up to {:.0} CPU seconds. It prints one line per batch. {continuation} If it fails for another reason, record that reason. The hub files a ticket for any family left unverified. {closing}{diagnostics}",
                offer.commit,offer.cpu_s)),
            acceptance: Some("Record executed CPU time and any shortfall. An expired or disabled allocation runs no work.".into()),
            metadata: Some([("nightly_audit".to_owned(),serde_json::json!({"commit":offer.commit,"family":family,"night":offer.night}))].into()),
            labels: Some(labels),
            needs_os: needs_os.map(Some),
            ticket_type: Some(TicketType::Task),
            status: Some(Status::Open),
            priority: Some(1),
            allocation: Some(Some(1000)),
            ..TicketFields::default()
        };
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                fields,
                parent: None,
                deps: Vec::new(),
                request_key: Some(format!("nightly-{}-{family}", offer.night)),
            }],
        };
        if let BatchOutcome::Applied(reply) =
            batch::apply(conn, &request, SCHEDULE.actor, SCHEDULE.machine, now)?
        {
            let id = &reply.results[0].id;
            nightly::mark(conn, &offer, id)?;
            filed.push(id.to_string());
        }
    }
    Ok(filed)
}

/// The comment that carries one night's figures. Its first line names the night and family, so
/// a later pass can tell it was already posted, and every later line is `name: value` so a
/// worker can compare successive nights.
fn result_text(night: &nightly::Night) -> String {
    format!(
        "Nightly audit result for {family} on {date}\n\
         pin: {commit}\n\
         kind: {kind}\n\
         allowance: {limit:.0} CPU seconds\n\
         charged: {spent:.0} CPU seconds\n\
         with outcomes: {executed:.0} CPU seconds in {batches} batches\n\
         failed results: {failed}\n\
         missing results: {empty} runs, {empty_s:.0} CPU seconds\n\
         verdict: {verdict}",
        family = night.family,
        date = night.night,
        commit = night.commit,
        kind = if night.matrix {
            "matrix"
        } else {
            "exploration"
        },
        limit = night.limit_s,
        spent = night.spent_s,
        executed = night.executed_s,
        batches = night.batches,
        failed = night.failed,
        empty = night.empty,
        empty_s = night.empty_s,
        verdict = night.verdict(),
    )
}

/// Posts each expired night's figures once, as a comment on its nightly ticket, so a cloud
/// worker (which cannot query the hub) reads them from the ticket's history. A night with no
/// ticket has its figures carried by its repair instead. Raw rows are never posted.
fn results(conn: &mut Connection, now: Timestamp) -> Result<()> {
    use ignite_core::protocol::tickets::{BatchRequest, Operation};
    use ignite_store::hub::batch;

    for night in nightly::expired(conn, now)? {
        let Some(ticket) = night.ticket.as_deref() else {
            continue;
        };
        let text = result_text(&night);
        let first = text.lines().next().unwrap_or_default();
        let posted = ignite_store::hub::tickets::comments(conn, ticket)?
            .iter()
            .any(|c| c.text.lines().next() == Some(first));
        if posted {
            continue;
        }
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Comment {
                id: ticket.to_owned(),
                text,
            }],
        };
        batch::apply(
            conn,
            &request,
            filing::UPKEEP.actor,
            filing::UPKEEP.machine,
            now,
        )?;
    }
    Ok(())
}

/// Files one ticket per family that a finished night left unverified, so that a family going
/// without its audit is repaired rather than closed away with its nightly ticket. A family
/// short again while its ticket is open adds the night to that ticket. Every expired night's
/// result is attached to its nightly ticket first, passing nights included.
pub(super) fn shortfalls(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    results(conn, now)?;
    let mut filed = Vec::new();
    for short in nightly::shortfalls(conn, now)? {
        let family = &short.family;
        let held = short.ticket.as_deref().map_or_else(
            || format!("No nightly ticket was filed.\n\n{}", result_text(&short)),
            |id| {
                format!(
                    "The figures are in the comment \"Nightly audit result for {family} on {}\" \
                     of nightly ticket {id} (`ignite ticket show {id}`).",
                    short.night
                )
            },
        );
        let body = format!(
            "The nightly {family} audit for {night} at commit {commit} left the family unverified: \
             {verdict}. {held}\n\n\
             Find why the work did not run, fix it, and check that the next night's audit of \
             {family} runs in full by comparing its result comment with this one.",
            night = short.night,
            commit = short.commit,
            verdict = short.verdict(),
        );
        let filing = Filing {
            signature: Signature::of_subject(&format!("nightly {family}"), "audit-shortfall"),
            evidence: short.night.clone(),
            fields: TicketFields {
                title: Some(format!("Nightly {family} audit went unverified")),
                body: Some(body),
                acceptance: Some(format!(
                    "A night's audit of {family} runs its whole allowance, or its matrix, with a result."
                )),
                ticket_type: Some(TicketType::Bug),
                priority: Some(1),
                labels: Some(vec!["audit".to_owned(), "tier:high".to_owned()]),
                ..TicketFields::default()
            },
            deps: Vec::new(),
            released: true,
            person: false,
            any_machine: true,
        };
        let done = filing::file(conn, filing::UPKEEP, &filing, now)?;
        if done.change != filing::Change::Unchanged {
            filed.push(done.ticket);
        }
    }
    Ok(filed)
}
