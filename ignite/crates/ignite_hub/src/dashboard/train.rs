//! One release train's page, at `/trains/<id>`: its state and times, a timeline of its phases
//! and every verification round on each platform, the rounds as a table, the checks it ran by
//! generation, platform and family ([`super::train_checks`]), the landings it carried and the
//! repairs, remedies and Git effects in its journal.
// Pages are built from many small fragments; building them with `format!` reads better than
// the allocation-free forms these lints suggest.
#![allow(clippy::format_collect, clippy::format_push_string)]

use rusqlite::{Connection, OptionalExtension};

use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    BranchDisposition, Effect, Operation, Phase, Pin, Record, Remedy, RemedyEntry, RoundOutcome,
    TrainId,
};
use ignite_store::hub::train::repairs::Cause;
use ignite_store::hub::train::{self, timeline};

use super::checks::charts::{self, Span};
use super::checks::{card, legend};
use super::common::{SITE_ICONS, brand};
use super::components::{self as c, Feed, PageOptions, esc};
use super::data::ReadError;
use super::references::ticket_url;
use super::spend_view::duration;
use super::trains::{PATH, open_table, outcome, pacific, phase_colour, phase_label, short};

/// A train page's frame: the crumbs back to the list of trains and `body`.
pub(super) fn frame(
    (root, seq): (&str, &str),
    heading: &str,
    crumbs: Vec<(String, Option<String>)>,
    sub: &str,
    body: &str,
) -> PageOptions {
    let mut trail = vec![
        ("Tickets".to_owned(), Some(root.to_owned())),
        ("Trains".to_owned(), Some(format!("{root}{PATH}"))),
    ];
    trail.extend(crumbs);
    PageOptions {
        title: format!("{heading} · {}", brand()),
        body: c::title(heading, "Release train", sub) + &super::attention::nav(root) + body,
        feed: Some(Feed {
            seq: seq.to_owned(),
            tickets: None,
        }),
        root: root.to_owned(),
        asset_root: Some("/".to_owned()),
        icons: Some(SITE_ICONS),
        crumbs: trail,
        brand: brand(),
        ..PageOptions::default()
    }
}

/// The page of train `id`, or `None` if the hub has no such train.
pub(crate) fn options(
    conn: &Connection,
    (root, seq): (&str, &str),
    id: u64,
    now: Timestamp,
) -> Result<Option<PageOptions>, ReadError> {
    let Some(record) = train::record(conn, TrainId(id))? else {
        return Ok(None);
    };
    let summary = timeline::summaries(conn)?
        .into_iter()
        .find(|s| s.record.pin.train.0 == id);
    let Some(summary) = summary else {
        return Ok(None);
    };
    let rounds = timeline::rounds(conn, record.pin.train)?;
    let (effects, remedies) = train::entries(conn, record.pin.train)?;
    let heading = format!("Train {id}");
    let timeline = c::section(
        "Timeline",
        &timeline_chart(&summary, &rounds, now),
        None,
        None,
        3,
    );
    let landed = landings(conn, root, record.pin.train)?;
    let deadline = ignite_store::hub::candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .and_then(|settings| settings.deadline(&record));
    let body = c::layout(&timeline, &facts(&summary, deadline, now))
        + &c::section(
            "Checks",
            &super::train_checks::section(conn, root, &record)?,
            None,
            None,
            3,
        )
        + &c::section(
            "Rounds",
            &rounds_table(&rounds),
            Some(rounds.len()),
            None,
            3,
        )
        + &c::section(
            "Journal",
            &journal(conn, root, &summary, &effects, &remedies)?,
            None,
            None,
            3,
        )
        + &c::section(
            "Landings",
            &c::disclosure(
                &format!(
                    "{} landing groups, {} tickets, {} deferred",
                    summary.groups, summary.tickets, summary.deferred
                ),
                &landed,
                false,
            ),
            None,
            None,
            3,
        );
    Ok(Some(frame(
        (root, seq),
        &heading,
        vec![(heading.clone(), None)],
        &sentence(&summary, now),
        &body,
    )))
}

/// The line under the title: what the train did and how long it took.
fn sentence(summary: &timeline::Summary, now: Timestamp) -> String {
    let record = &summary.record;
    let started = record.started_at;
    match (summary.shipped_at, record.phase) {
        (Some(shipped), _) => format!(
            "Shipped {} after {}, in {} generation{}.",
            ignite_core::shutdown::local_text(
                shipped,
                ignite_core::time::pacific_offset_minutes(shipped)
            ),
            duration(shipped.seconds_since(started)),
            record.pin.generation,
            if record.pin.generation == 1 { "" } else { "s" }
        ),
        (None, Phase::Complete) => "Complete.".to_owned(),
        (None, phase) => format!(
            "{} for {}, generation {}.",
            phase_label(phase),
            duration(now.seconds_since(started)),
            record.pin.generation
        ),
    }
}

/// The train's elapsed time against `deadline`: until it shipped, or until `now` while it runs.
fn deadline_fact(summary: &timeline::Summary, deadline: Timestamp, now: Timestamp) -> String {
    let started = summary.record.started_at;
    let allowed = deadline.seconds_since(started);
    let end = summary.shipped_at.unwrap_or(now);
    let elapsed = end.seconds_since(started).max(0.0);
    let measure = if elapsed > allowed {
        format!(
            "{} of {}, past it by {}",
            duration(elapsed),
            duration(allowed),
            duration(elapsed - allowed)
        )
    } else {
        format!("{} of {}", duration(elapsed), duration(allowed))
    };
    format!("{} {}", pacific(deadline), c::muted(&esc(&measure)))
}

fn facts(summary: &timeline::Summary, deadline: Option<Timestamp>, now: Timestamp) -> String {
    let record = &summary.record;
    let (label, tone) = outcome(record);
    let maybe = |time: Option<Timestamp>| time.map_or_else(|| c::muted("–"), pacific);
    let mut items = vec![
        (
            "State".to_owned(),
            c::chip(label, tone, record.blocked.as_deref()),
        ),
        ("Cutoff".to_owned(), pacific(record.cutoff)),
        ("Cut".to_owned(), pacific(record.started_at)),
        ("Shipped".to_owned(), maybe(summary.shipped_at)),
        ("Complete".to_owned(), maybe(summary.completed_at)),
        (
            "Total time".to_owned(),
            esc(&duration(super::trains::total_seconds(summary, now))),
        ),
        ("Cut commit".to_owned(), short(record.cut.as_str())),
        (
            "Head".to_owned(),
            format!(
                "{} {}",
                short(record.pin.head.as_str()),
                c::muted(&format!("generation {}", record.pin.generation))
            ),
        ),
        (
            "Expected master".to_owned(),
            short(record.expected_master.as_str()),
        ),
        (
            "Deadline".to_owned(),
            deadline.map_or_else(|| c::muted("–"), |at| deadline_fact(summary, at, now)),
        ),
        ("Escalates".to_owned(), pacific(record.escalate_at)),
        ("First failure".to_owned(), maybe(record.first_failure_at)),
        ("Defers at".to_owned(), maybe(record.defer_at)),
    ];
    if let Some(reason) = &record.blocked {
        items.push(("Blocked".to_owned(), esc(reason)));
    }
    for (platform, block) in &record.verification_blocks {
        items.push((
            format!("Paused on {platform}"),
            format!(
                "{} {}",
                esc(&block.reason),
                c::muted(&format!("until {}", pacific(block.retry_at)))
            ),
        ));
    }
    if !summary.owes.is_empty() {
        items.push((
            "Owes".to_owned(),
            summary
                .owes
                .iter()
                .map(|l| esc(l))
                .collect::<Vec<_>>()
                .join("<br>"),
        ));
    }
    if let Some(build) = &record.broken_build {
        items.push(("Broken build".to_owned(), c::mono(build.check.as_str())));
    }
    c::meta(&items)
}

/// The phases on one lane and each platform's rounds on another, over the train's life.
fn timeline_chart(summary: &timeline::Summary, rounds: &[RoundOutcome], now: Timestamp) -> String {
    let start = summary.record.started_at;
    let end = summary.completed_at.unwrap_or(now);
    let offset = |time: Timestamp| time.seconds_since(start).max(0.0);
    let phases = &summary.phases;
    let phase_spans: Vec<Span> = phases
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.phase != Phase::Complete)
        .map(|(i, entry)| {
            let until = phases.get(i + 1).map_or(end, |next| next.at);
            (
                offset(entry.at),
                offset(until),
                phase_colour(entry.phase),
                format!(
                    "{} (generation {}) for {}",
                    phase_label(entry.phase),
                    entry.generation,
                    duration(until.seconds_since(entry.at))
                ),
            )
        })
        .collect();
    let mut lanes = vec![("Phase".to_owned(), phase_spans)];
    let mut platforms: Vec<_> = rounds.iter().map(|r| r.platform).collect();
    platforms.sort();
    platforms.dedup();
    for platform in platforms {
        let spans = rounds
            .iter()
            .filter(|round| round.platform == platform)
            .map(|round| {
                let colour = if round.error.is_some() {
                    "--tone-red"
                } else {
                    "--tone-blue"
                };
                (
                    offset(round.started_at),
                    offset(round.ended_at),
                    colour,
                    round_hover(round),
                )
            })
            .collect();
        lanes.push((format!("{platform} rounds"), spans));
    }
    let marker = summary
        .shipped_at
        .map(|shipped| (offset(shipped), "Shipped".to_owned()));
    let mut keys: Vec<(&str, &str)> = super::trains::PHASES[..5]
        .iter()
        .map(|(_, label, colour)| (*label, *colour))
        .collect();
    keys.push(("Round with an error", "--tone-red"));
    let note = if phases.iter().any(|p| p.inferred) {
        "This train ran before the hub logged phases, so its phases are read from its Git \
         journal and its repairing time is not known."
    } else {
        "Minutes from the cut. Hover over a span for its details."
    };
    card(
        "Phases and rounds",
        note,
        &(charts::lanes(&lanes, offset(end).max(1.0), marker) + &legend(&keys)),
    )
}

fn round_hover(round: &RoundOutcome) -> String {
    let took = duration(round.ended_at.seconds_since(round.started_at));
    let mut text = format!(
        "{} generation {}: {took}, {} ran, {} cached, {} verdicts",
        round.platform, round.pin.generation, round.ran, round.cached, round.verdicts
    );
    if let Some(error) = &round.error {
        text.push_str(&format!(". Error: {error}"));
    }
    if let Some(waiting) = &round.waiting {
        text.push_str(&format!(". Waits for {waiting}"));
    }
    text
}

fn rounds_table(rounds: &[RoundOutcome]) -> String {
    if rounds.is_empty() {
        return c::empty("No verifier has reported a round for this train.");
    }
    let rows: Vec<Vec<String>> = rounds
        .iter()
        .rev()
        .map(|round| {
            vec![
                round.pin.generation.to_string(),
                esc(round.platform.as_str()),
                pacific(round.started_at),
                esc(&duration(round.ended_at.seconds_since(round.started_at))),
                round.ran.to_string(),
                round.cached.to_string(),
                round.verdicts.to_string(),
                match (&round.error, &round.waiting) {
                    (Some(error), _) => esc(error),
                    (None, Some(waiting)) => esc(&format!("waits for {waiting}")),
                    (None, None) => c::muted("ok"),
                },
            ]
        })
        .collect();
    open_table(
        &[
            "Generation",
            "Platform",
            "Started",
            "Took",
            "Ran",
            "Cached",
            "Verdicts",
            "Result",
        ],
        &[0, 4, 5, 6],
        &rows,
    )
}

/// A ticket's title, if the hub has the ticket.
fn ticket_title(conn: &Connection, id: &str) -> Result<Option<String>, ReadError> {
    Ok(conn
        .query_row("SELECT title FROM tickets WHERE id=?1", [id], |row| {
            row.get::<_, String>(0)
        })
        .optional()?)
}

fn ticket_link(conn: &Connection, root: &str, id: &str) -> Result<String, ReadError> {
    let title = ticket_title(conn, id)?.unwrap_or_default();
    Ok(c::link(
        &ticket_url(root, id),
        &esc(&format!("{id} {title}")),
        None,
        "",
    ))
}

fn disposition_text(disposition: &BranchDisposition) -> String {
    match disposition {
        BranchDisposition::Pending => "pending".to_owned(),
        BranchDisposition::Retained => "retained".to_owned(),
        BranchDisposition::Removed(commit) => format!("removed by {}", short(commit.as_str())),
        BranchDisposition::Applied(commit) => format!("applied as {}", short(commit.as_str())),
        BranchDisposition::Equivalent(commit) => {
            format!("equivalent to {}", short(commit.as_str()))
        }
        BranchDisposition::Adaptation(ticket) => format!("adapted by {}", esc(ticket.as_str())),
        BranchDisposition::IntentionalDifference(why) => format!("kept apart: {}", esc(why)),
    }
}

fn landings(conn: &Connection, root: &str, id: TrainId) -> Result<String, ReadError> {
    let groups = train::groups(conn, id)?;
    if groups.is_empty() {
        return Ok(c::empty("The cut carried no landing."));
    }
    let decisions = train::dispositions(conn, id)?;
    let mut rows = Vec::new();
    for group in &groups {
        let mut tickets = Vec::new();
        for (ticket, _) in &group.tickets {
            tickets.push(ticket_link(conn, root, ticket.as_str())?);
        }
        let deferred = decisions
            .iter()
            .find(|d| d.source == group.receipt)
            .map_or_else(String::new, |d| {
                c::chip("Deferred", c::Tone::Orange, None)
                    + " "
                    + &c::muted(&format!(
                        "train {}, staging {}",
                        disposition_text(&d.train),
                        disposition_text(&d.staging)
                    ))
            });
        rows.push(vec![
            short(group.receipt.as_str()),
            pacific(group.accepted_at),
            tickets.join("<br>"),
            group.commits.len().to_string(),
            deferred,
        ]);
    }
    Ok(open_table(
        &["Receipt", "Landed", "Tickets", "Commits", "Deferral"],
        &[3],
        &rows,
    ))
}

fn operation_text(operation: &Operation) -> String {
    match operation {
        Operation::Cut => "Cut the train".to_owned(),
        Operation::Verify(os) => format!("Verify on {os}"),
        Operation::Recheck(os) => format!("Run a deferred landing's failing checks again on {os}"),
        Operation::Attribute(os) => format!("Attribute failures on {os}"),
        Operation::Repair(commit) => format!("Repair {}", short(commit.as_str())),
        Operation::Propagate(commit) => {
            format!("Carry repair {} to staging", short(commit.as_str()))
        }
        Operation::RevertTrain(commit) => format!("Undo {} on the train", short(commit.as_str())),
        Operation::RevertStaging(commit) => {
            format!("Undo {} on staging", short(commit.as_str()))
        }
        Operation::Exclude(commit) => format!("Exclude {}", short(commit.as_str())),
        Operation::Promote => "Move master to the head".to_owned(),
        Operation::Reconcile => "Join master into staging".to_owned(),
    }
}

/// Who a journaled remedy came from. The hub writes the result of a recheck itself.
fn remedy_author(remedy: &Remedy) -> &'static str {
    match remedy {
        Remedy::Rechecked { .. } => "Recheck",
        Remedy::Relist(_) | Remedy::Recut | Remedy::Nominate { .. } => "Operator remedy",
    }
}

/// Each generation the train started after its cut, with its cause.
fn generations(conn: &Connection, pin: &Pin) -> Result<Vec<(Timestamp, String)>, ReadError> {
    Ok(train::generations::entries(conn, pin)?
        .into_iter()
        .map(|generation| {
            let cause = c::muted(&esc(&format!("because {}", generation.cause)));
            let line = format!("Generation {} began {cause}", generation.pin.generation);
            (generation.at, line)
        })
        .collect())
}

/// Each step of the train's join with staging, with how long it took.
fn join_steps(conn: &Connection, record: &Record) -> Result<Vec<(Timestamp, String)>, ReadError> {
    Ok(train::join_steps::entries(conn, record)?
        .into_iter()
        .map(|entry| {
            let took = entry.ended_at.map_or_else(
                || "not finished".to_owned(),
                |end| duration(end.seconds_since(entry.at)),
            );
            let took = c::muted(&esc(&format!("· {took}")));
            (
                entry.at,
                format!("Join with staging: {} {took}", entry.step),
            )
        })
        .collect())
}

/// One journal line for each check switched off for the train, by upkeep or by hand.
fn switch_offs(
    conn: &Connection,
    id: ignite_core::tipround::shared::train::TrainId,
) -> Result<Vec<(Timestamp, String)>, ReadError> {
    Ok(train::switch_offs::entries(conn, id)?
        .into_iter()
        .map(|off| {
            let detail = match &off.ticket {
                Some(ticket) => format!(
                    "· generation {} · {ticket}: {}",
                    off.pin.generation, off.reason
                ),
                None => format!("· generation {}: {}", off.pin.generation, off.reason),
            };
            (
                off.at,
                format!(
                    "Switched off {} {}",
                    c::mono(&esc(off.check.as_str())),
                    c::muted(&esc(&detail))
                ),
            )
        })
        .collect())
}

/// Phase changes, Git effects, operator remedies, new generations with their causes, checks
/// switched off and repair tickets, oldest first.
/// What a repair ticket is for.
fn repaired(repair: &train::repairs::Repair) -> String {
    match &repair.cause {
        Cause::Landing(commit) => format!("for landing {}", short(commit.as_str())),
        Cause::Unattributed if repair.evidence.iter().any(|s| s.culprit().is_some()) => {
            "for all of a generation's failures".to_owned()
        }
        Cause::Unattributed => "for a failure no landing was found for".to_owned(),
        Cause::Infrastructure(os) => format!("for an infrastructure fault on {os}"),
    }
}

fn journal(
    conn: &Connection,
    root: &str,
    summary: &timeline::Summary,
    effects: &[Effect],
    remedies: &[RemedyEntry],
) -> Result<String, ReadError> {
    let mut entries: Vec<(Timestamp, String)> = Vec::new();
    for entry in &summary.phases {
        let guess = if entry.inferred {
            c::muted(" (read from the Git journal)")
        } else {
            String::new()
        };
        entries.push((
            entry.at,
            format!(
                "{} {}{guess}",
                c::dot(
                    super::trains::tone_of(entry.phase),
                    phase_label(entry.phase),
                    None
                ),
                c::muted(&format!("generation {}", entry.generation))
            ),
        ));
    }
    for effect in effects {
        let state = match (&effect.observed, effect.finalized_at) {
            (_, Some(at)) => format!("finished {}", pacific(at)),
            (Some(seen), None) => format!("seen {}, not finished", pacific(seen.at)),
            (None, None) => "not yet observed".to_owned(),
        };
        let removed = if effect.removed_groups.is_empty() {
            String::new()
        } else {
            c::muted(&format!(
                " · removes {}",
                effect
                    .removed_groups
                    .iter()
                    .map(|g| short(g.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        };
        entries.push((
            effect.intended_at,
            format!(
                "{} → {} {}{removed}",
                operation_text(&effect.intent.operation),
                short(effect.intent.target.as_str()),
                c::muted(&format!(
                    "· generation {} · {state}",
                    effect.intent.lease.pin.generation
                ))
            ),
        ));
    }
    for remedy in remedies {
        entries.push((
            remedy.at,
            format!(
                "{} {} {}",
                remedy_author(&remedy.remedy),
                c::mono(&format!("{:?}", remedy.remedy)),
                c::muted(&esc(&format!(
                    "by {}: {}",
                    remedy.machine.as_str(),
                    remedy.reason
                )))
            ),
        ));
    }
    entries.extend(generations(conn, &summary.record.pin)?);
    entries.extend(join_steps(conn, &summary.record)?);
    entries.extend(switch_offs(conn, summary.record.pin.train)?);
    for (ticket, repair) in train::repairs::owners(conn, summary.record.pin.train)? {
        let filed: Option<String> = conn
            .query_row(
                "SELECT created_at FROM tickets WHERE id=?1",
                [ticket.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        let at = filed
            .and_then(|text| Timestamp::parse(&text).ok())
            .unwrap_or(summary.record.started_at);
        entries.push((
            at,
            format!(
                "Repair ticket {} {}",
                ticket_link(conn, root, ticket.as_str())?,
                c::muted(&repaired(&repair))
            ),
        ));
    }
    if entries.is_empty() {
        return Ok(c::empty("Nothing is in this train's journal."));
    }
    entries.sort_by_key(|(at, _)| *at);
    Ok(c::timeline(entries.iter().map(|(at, body)| {
        c::timeline_entry(body, &pacific(*at), "", false)
    })))
}
