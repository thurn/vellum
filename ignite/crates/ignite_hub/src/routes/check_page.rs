//! JSON response bounds for paged check history and frozen tip costs.

use std::collections::BTreeMap;

use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::{
    CHECK_COST_PAGE_SIZE, CHECK_PAGE_BYTES, CHECK_STATS_PAGE_SIZE, CheckStates, CheckStats,
    CheckStatsPage, CheckStatsReply, OpenRegression, OpenRegressions,
};
use ignite_store::hub::{check_state, checks, retirements, tips};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::json;

use super::Response;
use super::checks::{failure, store_failure};

/// Answers both the private and cloud history routes. The old reply is kept for clients
/// that omit `limit`. An empty `area=` asks for states and costs without area counts.
pub(super) fn stats(
    conn: &Connection,
    query: &[(String, String)],
    now: ignite_core::time::Timestamp,
) -> Result<Response, Response> {
    let param = |name| {
        query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    if param("check").is_some() {
        return states(conn, query);
    }
    let family = param("family").ok_or_else(|| failure(400, "missing the family parameter"))?;
    if param("retired") == Some("1") {
        return reply(512, |limit| {
            retirements::page(conn, family, param("after").unwrap_or(""), limit)
                .map_err(|e| store_failure(&e))
        });
    }
    let zstd = param("zstd") == Some("1");
    let pack = |response| {
        if zstd {
            super::listings::compressed(response)
        } else {
            response
        }
    };
    if param("not_on") == Some("1") {
        return not_on(conn, family, param("after").unwrap_or("")).map(pack);
    }
    if param("stage_history") == Some("1") {
        let signals = ignite_store::hub::check_run_days::stage_history(conn, family, now)
            .map_err(|e| store_failure(&e))?;
        if serde_json::to_vec(&signals).map_or(true, |s| s.len() > CHECK_PAGE_BYTES) {
            return Err(failure(413, "discovery history exceeds one page"));
        }
        return Ok(Response::json(200, &json!(signals)));
    }
    let areas: Vec<&str> = query
        .iter()
        .filter(|(key, _)| key == "area")
        .map(|(_, value)| value.as_str())
        .collect();
    let filter = (!areas.is_empty()).then_some(areas.as_slice());
    // `day` (days since the Unix epoch) asks for the record as it stood at that day's start,
    // which tip verification scores from (see `checks::stats_for_day`).
    let day: Option<i64> = param("day")
        .map(str::parse)
        .transpose()
        .map_err(|_| failure(400, "invalid day"))?;
    // `platform` (empty for portable checks) asks for each check's newest result on it, read
    // as it is now even with `day` (see `checks::fill_last_results`).
    let platform = param("platform");
    let fill = |checks: &mut [CheckStats]| match platform {
        Some(platform) => {
            checks::fill_last_results(conn, checks, platform).map_err(|e| store_failure(&e))
        }
        None => Ok(()),
    };
    let Some(requested) = param("limit") else {
        let mut reply = match day {
            Some(day) => checks::stats_for_day(conn, family, filter, day),
            None => checks::stats_for(conn, family, filter),
        }
        .map_err(|e| store_failure(&e))?;
        fill(&mut reply.checks)?;
        return Ok(pack(Response::json(200, &serde_json::json!(reply))));
    };
    let requested = requested
        .parse()
        .map_err(|_| failure(400, "invalid page limit"))?;
    let after: Option<CheckName> = param("after")
        .map(str::parse)
        .transpose()
        .map_err(|e| failure(400, &format!("{e}")))?;
    let max = if areas == [""] && platform.is_none() && day.is_none() {
        CHECK_COST_PAGE_SIZE
    } else {
        CHECK_STATS_PAGE_SIZE
    };
    reply(limit(requested, max)?, |limit| {
        let mut page = checks::stats_page(conn, family, filter, after.as_ref(), limit, day)
            .map_err(|e| store_failure(&e))?;
        fill(&mut page.reply.checks)?;
        Ok(page)
    })
    .map(pack)
}

/// The checks of `family` that are not switched on, in the reply a hub without this parameter
/// gives for every check, so a reader need not know which one answered.
fn not_on(conn: &Connection, family: &str, after: &str) -> Result<Response, Response> {
    reply(CHECK_COST_PAGE_SIZE, |limit| {
        let mut rows =
            check_state::not_on(conn, family, after, limit).map_err(|e| store_failure(&e))?;
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next_after = rows.last().filter(|_| more).map(|(check, _)| check.clone());
        let checks = rows
            .into_iter()
            .map(|(check, state)| CheckStats {
                check,
                family: family.into(),
                state,
                areas: Vec::new(),
                median_cost: None,
                unit: "".into(),
                last_result: None,
            })
            .collect();
        Ok(CheckStatsPage {
            reply: CheckStatsReply {
                family: family.to_owned(),
                family_rate: 0.0,
                runs: None,
                checks,
                startup_billions: None,
                startup_cpu_s: None,
            },
            next_after,
        })
    })
}

/// Whether each check named by a `check` parameter is switched on.
fn states(conn: &Connection, query: &[(String, String)]) -> Result<Response, Response> {
    let mut states = BTreeMap::new();
    for (_, name) in query.iter().filter(|(key, _)| key == "check") {
        let check: CheckName = name.parse().map_err(|e| failure(400, &format!("{e}")))?;
        if let Some(state) = check_state::state(conn, name).map_err(|e| store_failure(&e))? {
            states.insert(check, state);
        }
    }
    Ok(Response::json(200, &json!(CheckStates { states })))
}

pub(super) fn limit(requested: usize, max: usize) -> Result<usize, Response> {
    if requested == 0 {
        return Err(failure(400, "the page limit must be positive"));
    }
    Ok(requested.min(max))
}

/// A row limit usually suffices, but names and area counts vary in size. Build a shorter
/// page if its serialized body would exceed the response limit.
pub(super) fn reply<T: Serialize>(
    limit: usize,
    build: impl FnMut(usize) -> Result<T, Response>,
) -> Result<Response, Response> {
    bounded(limit, CHECK_PAGE_BYTES, build)
}

fn bounded<T: Serialize>(
    mut limit: usize,
    bytes: usize,
    mut build: impl FnMut(usize) -> Result<T, Response>,
) -> Result<Response, Response> {
    loop {
        let page = build(limit)?;
        let body = serde_json::to_vec(&page).map_err(|e| failure(500, &e.to_string()))?;
        if body.len() <= bytes {
            return Ok(Response {
                status: 200,
                content_type: "application/json",
                body,
                headers: Vec::new(),
            });
        }
        if limit == 1 {
            return Err(failure(413, "one check record exceeds the page size"));
        }
        limit /= 2;
    }
}

/// The private family report covers shared products. The product report
/// counts only gate builds with a known commit and can filter compile units.
pub(super) fn builds(
    conn: &Connection,
    query: &[(String, String)],
    now: ignite_core::time::Timestamp,
) -> Result<Response, Response> {
    use ignite_core::time::Timestamp;
    use ignite_store::hub::build_report::{self, Scope};
    let mut family = None;
    let mut product = None;
    let mut since = None;
    let mut until = None;
    let mut crates = Vec::new();
    for (key, value) in query {
        if value.trim().is_empty() || value.len() > 255 {
            return Err(failure(400, "invalid build report parameter"));
        }
        match key.as_str() {
            "family" if family.is_none() => family = Some(value),
            "product" if product.is_none() => product = Some(value),
            "until" if until.is_none() => {
                until = Some(Timestamp::parse(value).map_err(|_| failure(400, "invalid until"))?);
            }
            "since" if since.is_none() => {
                since = Some(Timestamp::parse(value).map_err(|_| failure(400, "invalid since"))?);
            }
            "crate" if crates.len() < 256 => crates.push(value.clone()),
            _ => {
                return Err(failure(
                    400,
                    "unknown or repeated parameter, or more than 256 crates",
                ));
            }
        }
    }
    let since = since.unwrap_or_else(|| now.plus_seconds(-30.0 * 86_400.0));
    if !(0.0..=90.0 * 86_400.0).contains(&now.seconds_since(since)) {
        return Err(failure(400, "since must be within the last 90 days"));
    }
    // Database timestamps have millisecond precision and the report includes both endpoints.
    let through = until.map_or(now, |ts| ts.plus_seconds(-0.001));
    if through < since || through > now {
        return Err(failure(
            400,
            "until must be after since and no later than now",
        ));
    }
    let scope = match (family, product) {
        (Some(family), None) if crates.is_empty() => Scope::Family(
            super::dispatch::family_products(conn, family).map_err(|e| store_failure(&e))?,
        ),
        (None, Some(product)) => Scope::Gate {
            product,
            crates: &crates,
        },
        _ => {
            return Err(failure(
                400,
                "provide a family or a product with optional crates",
            ));
        }
    };
    let report = build_report::read(conn, since, through, scope).map_err(|e| store_failure(&e))?;
    Ok(Response::json(200, &serde_json::json!(report)))
}

/// Every check with an open regression, the open ticket that holds it, and whether it is
/// switched off, then each check a landing retired that no verified tip has confirmed absent
/// yet, marked `retiring`.
pub(super) fn open_regressions(
    conn: &Connection,
    gate: Option<&str>,
    own_only: bool,
) -> Result<Response, Response> {
    let rows = tips::open_regression_states(conn).map_err(|e| store_failure(&e))?;
    let regressions = rows
        .into_iter()
        .map(|(check, ticket, off)| {
            Ok(OpenRegression {
                off,
                retiring: false,
                check: check
                    .parse()
                    .map_err(|e| failure(500, &format!("check name {check:?}: {e}")))?,
                ticket: ticket
                    .parse()
                    .map_err(|e| failure(500, &format!("ticket ID {ticket:?}: {e}")))?,
            })
        })
        .collect::<Result<Vec<_>, Response>>()?;
    let mut regressions = regressions;
    if let Some(ticket) = gate {
        crate::upkeep::regressions::native::include_gate(conn, ticket, &mut regressions)
            .map_err(|e| store_failure(&e))?;
    }
    if own_only {
        regressions.retain(|row| Some(row.ticket.as_str()) == gate);
        return Ok(Response::json(200, &json!(OpenRegressions { regressions })));
    }
    for pending in retirements::unconfirmed(conn).map_err(|e| store_failure(&e))? {
        regressions.push(OpenRegression {
            off: true,
            retiring: true,
            check: pending
                .check
                .parse()
                .map_err(|e| failure(500, &format!("check name {:?}: {e}", pending.check)))?,
            ticket: pending
                .ticket
                .parse()
                .map_err(|e| failure(500, &format!("ticket ID {:?}: {e}", pending.ticket)))?,
        });
    }
    for (name, id, _) in retirements::pending_batch(conn).map_err(|e| store_failure(&e))? {
        if !regressions.iter().any(|row| row.check.as_str() == name) {
            regressions.push(OpenRegression {
                off: false,
                retiring: true,
                check: name
                    .parse()
                    .map_err(|e| failure(500, &format!("check name {name:?}: {e}")))?,
                ticket: id
                    .parse()
                    .map_err(|e| failure(500, &format!("ticket {id:?}: {e}")))?,
            });
        }
    }
    Ok(Response::json(200, &json!(OpenRegressions { regressions })))
}

/// The private CLI and a read-only snapshot use the same bounded projection.
pub(super) fn replay(
    conn: &Connection,
    query: &[(String, String)],
    now: ignite_core::time::Timestamp,
) -> Result<Response, Response> {
    let days = query
        .iter()
        .find(|(key, _)| key == "days")
        .and_then(|(_, v)| v.parse::<u32>().ok())
        .filter(|n| (1..=31).contains(n))
        .ok_or_else(|| failure(400, "days must be from 1 to 31"))?;
    let projection =
        ignite_store::hub::replay::project(conn, now.plus_seconds(-f64::from(days) * 86400.), now)
            .map_err(|e| store_failure(&e))?;
    if serde_json::to_vec(&projection).map_or(true, |s| s.len() > CHECK_PAGE_BYTES) {
        return Err(failure(413, "replay evidence exceeds one page"));
    }
    Ok(Response::json(200, &json!(projection)))
}

/// Deletion proposals can cover a large matrix. The ticket carries the
/// acceptance criteria and a sample. Pages retain the exact checklist.
pub(super) fn deletions(
    conn: &Connection,
    query: &[(String, String)],
) -> Result<Response, Response> {
    let get = |key: &str| {
        query
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    let ticket = get("ticket").ok_or_else(|| failure(400, "missing ticket"))?;
    let after = get("after").unwrap_or_default();
    reply(256, |size| {
        let mut select=conn.prepare_cached("SELECT check_name,reason FROM deletion_batch WHERE ticket=?1 AND check_name>?2 ORDER BY check_name LIMIT ?3")
            .map_err(|e|failure(500,&e.to_string()))?;
        let mut rows = select
            .query_map(
                rusqlite::params![ticket, after, i64::try_from(size).unwrap_or(256) + 1],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
            .map_err(|e| failure(500, &e.to_string()))?;
        let more = rows.len() > size;
        rows.truncate(size);
        Ok(json!({"checks":rows,"more":more}))
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekly_deletions_are_bounded_and_complete() {
        let conn = ignite_store::hub::open_in_memory().unwrap();
        for n in 0..257 {
            conn.execute(
                "INSERT INTO deletion_batch(ticket,check_name,reason) VALUES('AB123',?1,'weekly')",
                [format!("unit:{n:03}")],
            )
            .unwrap();
        }
        let get = |after: &str| {
            let page = deletions(
                &conn,
                &[
                    ("ticket".into(), "AB123".into()),
                    ("after".into(), after.into()),
                ],
            )
            .unwrap();
            serde_json::from_slice::<serde_json::Value>(&page.body).unwrap()
        };
        let first = get("");
        assert_eq!(first["more"], true);
        assert_eq!(first["checks"].as_array().unwrap().len(), 256);
        let second = get(first["checks"][255][0].as_str().unwrap());
        assert_eq!(second["more"], false);
        assert_eq!(second["checks"], json!([["unit:256", "weekly"]]));
    }

    #[test]
    fn check_pages_shrink_to_fit_the_serialized_response_limit() {
        let build = |limit| Ok(vec!["a\nb"; limit]);
        let response = bounded(4, 15, build).unwrap();
        assert_eq!(response.body, br#"["a\nb","a\nb"]"#);
        assert_eq!(bounded(4, 1, build).unwrap_err().status, 413);
    }
}
