//! The checks a release train ran: on its page, each generation's evidence by platform and
//! check family, with every failed check and where its time went; and the page of one family at
//! `/trains/<id>/<generation>/<platform>/<family>`, which lists the family's checks one by one.
// Pages are built from many small fragments; building them with `format!` reads better than
// the allocation-free forms these lints suggest.
#![allow(clippy::format_collect, clippy::format_push_string)]

use std::collections::{BTreeMap, HashMap};

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::config::Os;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Pin, Record, TrainId};
use ignite_store::hub::train::{self, timeline};

use super::components::{self as c, PageOptions, Tone, esc};
use super::data::ReadError;
use super::references::percent_encode;
use super::spend_view::duration;
use super::trains::{count, open_table, pacific, short, train_url};

/// The most checks the page of one family lists.
const LISTED: usize = 1000;

/// The address of the page of `family` on `platform` in `generation` of train `id`.
fn family_url(root: &str, id: u64, generation: u64, platform: Os, family: &str) -> String {
    format!(
        "{}/{generation}/{platform}/{}",
        train_url(root, id),
        percent_encode(family)
    )
}

/// What a path under `/trains/<id>/` names: a generation, a platform and a family.
pub(crate) fn parse_family(rest: &str) -> Option<(u64, Os, String)> {
    let mut parts = rest.splitn(3, '/');
    let generation = parts.next()?.parse().ok()?;
    let platform = parts.next()?;
    let platform = [Os::Macos, Os::Linux, Os::Windows]
        .into_iter()
        .find(|os| os.as_str() == platform)?;
    let family = decode(parts.next()?)?;
    (!family.is_empty() && !family.contains('/')).then_some((generation, platform, family))
}

/// `text` with its `%XX` escapes decoded.
fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The stored result of `key`: its outcome, the machine that produced it, when, and the end of
/// a failure's output.
struct Stored {
    outcome: String,
    machine: String,
    at: String,
    tail: Option<String>,
}

fn stored(conn: &Connection, key: &ResultKey) -> Result<Option<Stored>, ReadError> {
    Ok(conn
        .query_row(
            "SELECT r.outcome, COALESCE(m.name, r.machine), r.at, r.output_tail
             FROM results r LEFT JOIN machines m ON m.id = r.machine
             WHERE r.check_name=?1 AND r.hash=?2 AND r.platform=?3",
            params![
                key.check.as_str(),
                key.hash.as_str(),
                key.platform.map_or("", Os::as_str)
            ],
            |row| {
                Ok(Stored {
                    outcome: row.get(0)?,
                    machine: row.get(1)?,
                    at: row.get(2)?,
                    tail: row.get(3)?,
                })
            },
        )
        .optional()?)
}

fn result_text(stored: Option<&Stored>) -> String {
    stored.map_or_else(
        || c::muted("no stored result"),
        |s| {
            let at =
                ignite_core::time::Timestamp::parse(&s.at).map_or_else(|_| esc(&s.at), pacific);
            format!("{} on {} {at}", esc(&s.outcome), esc(&s.machine))
        },
    )
}

/// The end of a failure's output, folded.
fn tail(stored: Option<&Stored>) -> String {
    stored
        .and_then(|s| s.tail.as_deref())
        .filter(|tail| !tail.is_empty())
        .map_or_else(String::new, |tail| {
            c::disclosure(
                "Output",
                &format!("<pre class=\"c-mono\">{}</pre>", esc(tail)),
                false,
            )
        })
}

/// Batches run and answered from the cache at `head` on `platform`, and their wall time, by
/// family.
fn batches(
    conn: &Connection,
    head: &str,
    platform: Os,
    since: &str,
) -> Result<HashMap<String, (i64, i64, f64)>, ReadError> {
    let mut query = conn.prepare_cached(
        "SELECT COALESCE(r.family, ''), SUM(r.verb <> 'cached'), SUM(r.verb = 'cached'),
                SUM(r.wall_s)
         FROM records r JOIN machines m ON m.id = r.machine
         WHERE r.at >= ?1 AND r.commit_sha = ?2 AND r.class = 'tip' AND m.os = ?3
         GROUP BY 1",
    )?;
    let rows = query
        .query_map(params![since, head, platform.as_str()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get(1)?, row.get(2)?, row.get(3)?),
            ))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;
    Ok(rows)
}

fn platform_block(
    conn: &Connection,
    root: &str,
    record: &Record,
    counts: &timeline::EvidenceCounts,
) -> Result<String, ReadError> {
    let id = record.pin.train.0;
    let failed = counts.failed.len() as u64;
    let without = counts.required.saturating_sub(counts.passed + failed);
    let listing = if counts.listing_complete {
        c::chip("Listing complete", Tone::Green, None)
    } else {
        c::chip(
            "Listing incomplete",
            Tone::Orange,
            Some("The verifier has not listed every check it must run for this head."),
        )
    };
    let line = format!(
        "{listing} {} required · {} passed · {} failed · {} without a verdict · {} deferred",
        count(counts.required),
        count(counts.passed),
        count(failed),
        count(without),
        count(counts.deferred)
    );
    let mut failures = String::new();
    for key in &counts.failed {
        let result = stored(conn, key)?;
        failures += &c::row(
            &(c::dot(Tone::Red, "Failed", None) + " " + &c::mono(key.check.as_str())),
            &result_text(result.as_ref()),
            None,
        );
        failures += &tail(result.as_ref());
    }
    let ran = batches(
        conn,
        counts.head.as_str(),
        counts.platform,
        &record.started_at.to_string(),
    )?;
    let mut families: Vec<&timeline::FamilyVerdicts> = counts.families.iter().collect();
    let seconds = |family: &str| ran.get(family).map_or(0.0, |r| r.2);
    families.sort_by(|a, b| {
        (b.failed, b.without_verdict())
            .cmp(&(a.failed, a.without_verdict()))
            .then(seconds(&b.family).total_cmp(&seconds(&a.family)))
            .then(a.family.cmp(&b.family))
    });
    let rows: Vec<Vec<String>> = families
        .iter()
        .map(|family| {
            let (run, cached, wall) = ran.get(&family.family).copied().unwrap_or_default();
            let url = family_url(root, id, counts.generation, counts.platform, &family.family);
            vec![
                c::link(&url, &esc(&family.family), None, ""),
                count(family.required),
                count(family.passed),
                count(family.failed),
                count(family.without_verdict()),
                count(family.deferred),
                run.to_string(),
                cached.to_string(),
                esc(&duration(wall)),
            ]
        })
        .collect();
    let table = open_table(
        &[
            "Family",
            "Required",
            "Passed",
            "Failed",
            "No verdict",
            "Deferred",
            "Batches run",
            "Batches cached",
            "Run time",
        ],
        &[1, 2, 3, 4, 5, 6, 7],
        &rows,
    );
    let failures = if failures.is_empty() {
        String::new()
    } else {
        c::rows([failures])
    };
    Ok(c::subsection(
        counts.platform.as_str(),
        &format!("<p>{line}</p>{failures}{table}"),
        None,
        4,
    ))
}

/// The Checks section of `record`'s page: each generation's evidence, newest first. Only the
/// newest is open.
pub(crate) fn section(conn: &Connection, root: &str, record: &Record) -> Result<String, ReadError> {
    let counts = timeline::evidence_counts(conn, record.pin.train)?;
    if counts.is_empty() {
        return Ok(c::empty(
            "No verifier has reported evidence for this train yet.",
        ));
    }
    let mut generations: BTreeMap<u64, Vec<&timeline::EvidenceCounts>> = BTreeMap::new();
    for platform in &counts {
        generations
            .entry(platform.generation)
            .or_default()
            .push(platform);
    }
    let mut out = String::new();
    for (i, (generation, platforms)) in generations.iter().rev().enumerate() {
        let mut body = String::new();
        for platform in platforms {
            body += &platform_block(conn, root, record, platform)?;
        }
        let failed: usize = platforms.iter().map(|p| p.failed.len()).sum();
        let head = platforms
            .first()
            .map_or(String::new(), |p| short(p.head.as_str()));
        let summary = format!(
            "Generation {generation} · head {head} · {failed} failed check{}",
            if failed == 1 { "" } else { "s" }
        );
        out += &c::disclosure(&summary, &body, i == 0);
    }
    Ok(out)
}

/// The page of one family's checks in one generation on one platform, or `None` if the train
/// or its evidence there does not exist.
pub(crate) fn family_options(
    conn: &Connection,
    (root, seq): (&str, &str),
    id: u64,
    (generation, platform, family): (u64, Os, &str),
) -> Result<Option<PageOptions>, ReadError> {
    let Some(record) = train::record(conn, TrainId(id))? else {
        return Ok(None);
    };
    let Some(counts) = timeline::evidence_counts(conn, record.pin.train)?
        .into_iter()
        .find(|c| c.generation == generation && c.platform == platform)
    else {
        return Ok(None);
    };
    let pin = Pin {
        train: record.pin.train,
        generation,
        head: counts.head.clone(),
    };
    let checks = timeline::family_checks(conn, &pin, platform, family)?;
    let mut rows = Vec::new();
    for (key, verdict) in checks.iter().take(LISTED) {
        let (label, tone) = match verdict {
            timeline::Verdict::Failed => ("Failed", Tone::Red),
            timeline::Verdict::Missing => ("No verdict", Tone::Orange),
            timeline::Verdict::Passed => ("Passed", Tone::Green),
        };
        let result = stored(conn, key)?;
        let output = if *verdict == timeline::Verdict::Failed {
            tail(result.as_ref())
        } else {
            String::new()
        };
        rows.push(vec![
            c::mono(key.check.as_str()) + &output,
            c::dot(tone, label, None),
            c::mono(&key.hash.as_str().chars().take(12).collect::<String>()),
            result_text(result.as_ref()),
        ]);
    }
    let shown = if checks.len() > LISTED {
        format!(
            "<p class=\"c-muted\">The first {} of {} checks: failures, then checks without a \
             verdict, then passes.</p>",
            count(LISTED as u64),
            count(checks.len() as u64)
        )
    } else {
        String::new()
    };
    let deferred = counts
        .families
        .iter()
        .find(|f| f.family == family)
        .map_or(0, |f| f.deferred);
    let deferred = if deferred > 0 {
        format!(
            "<p class=\"c-muted\">{} deferred check{} of this family run after master \
             moves instead: they did not fit in the train's verification budget.</p>",
            count(deferred),
            if deferred == 1 { "" } else { "s" }
        )
    } else {
        String::new()
    };
    let body = if checks.is_empty() {
        deferred + &c::empty("This family has no required check here.")
    } else {
        deferred
            + &shown
            + &open_table(&["Check", "Verdict", "Inputs", "Stored result"], &[], &rows)
    };
    let heading = format!("{family} on {platform}");
    let train_heading = format!("Train {id}");
    Ok(Some(super::train::frame(
        (root, seq),
        &heading,
        vec![
            (train_heading, Some(train_url(root, id))),
            (format!("Generation {generation}"), None),
        ],
        &format!(
            "Generation {generation} of train {id}, head {}: every check of the family the \
             train required.",
            counts.head.as_str().chars().take(7).collect::<String>()
        ),
        &body,
    )))
}
