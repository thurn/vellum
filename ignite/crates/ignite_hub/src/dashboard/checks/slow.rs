//! The Checks page's "What's slow?" section: the costliest checks, their median cost against the tip budget and their recent runs.
// Every section's `part` has the same signature, so the page can dispatch to them by name; a
// section reads only the window's fields, which clippy would rather it borrowed.
#![allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
// Pages are built from many small fragments; building them with `format!` reads better than
// the allocation-free forms these lints suggest.
#![allow(clippy::format_collect, clippy::format_push_string)]

use rusqlite::Connection;

use ignite_core::time::Timestamp;

use super::charts::{number, spark};
use super::flaky::{ellipsized, family_chip, trimmed};
use super::{Window, card, headline, table};
use crate::dashboard::components::{self as c, esc};
use crate::dashboard::data::ReadError;

/// How many checks the section lists.
const TOP: usize = 10;

/// A tip budget's multiple past which the headline counts whole tip rounds.
const ROUNDS_FROM: f64 = 2.0;

/// The section's fragment, served at `/checks/part/<section>`, for the days in `window`.
pub fn part(conn: &Connection, window: Window, _now: Timestamp) -> Result<String, ReadError> {
    let ranked = ranking(conn, &window)?;
    let mut select = conn.prepare_cached(
        "SELECT k.check_name, c.family, k.median, k.costs
         FROM check_costs k JOIN checks c ON c.name = k.check_name
         WHERE k.unit = 'instructions' AND k.median IS NOT NULL
         ORDER BY k.median DESC, k.check_name LIMIT ?1",
    )?;
    let rows: Vec<(String, String, f64, Vec<f64>)> = select
        .query_map([TOP as i64], |row| {
            let costs: String = row.get(3)?;
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                serde_json::from_str(&costs).unwrap_or_default(),
            ))
        })?
        .collect::<Result<_, _>>()?;
    let Some((_, top_family, top, _)) = rows.first() else {
        return Ok(if ranked.is_empty() {
            c::empty("No check costs are recorded yet.")
        } else {
            ranked
        });
    };
    let budget = window.tip_billions.filter(|b| b.is_finite() && *b > 0.0);
    let sentence = match budget {
        Some(budget) if *top > ROUNDS_FROM * budget => {
            let rounds = (top / budget).floor();
            format!("One {top_family} check costs more than {rounds:.0} whole tip rounds")
        }
        _ => format!(
            "The slowest check costs {} billion instructions",
            number(*top)
        ),
    };
    let mut list = String::new();
    let mut numbers = Vec::new();
    for (name, family, median, costs) in &rows {
        let multiple = budget.map(|budget| median / budget);
        let times = multiple.map_or(String::new(), |m| {
            format!("<span class=\"c-num\">{}×</span>", number(m))
        });
        list.push_str(&format!(
            "<div class=\"c-checks-flaky-row\">{}<span class=\"c-checks-flaky-name\" title=\"{}\">{}</span>\
             <span class=\"c-num\">{}</span>{times}{}</div>",
            family_chip(family, window.days),
            esc(name),
            esc(&ellipsized(&trimmed(name, family))),
            number(*median),
            spark(costs)
        ));
        let mut cells = vec![family.clone(), name.clone(), number(*median)];
        if let Some(multiple) = multiple {
            cells.push(number(multiple));
        }
        numbers.push(cells);
    }
    let mut head = vec!["Family", "Check", "Median (billions)"];
    if budget.is_some() {
        head.push("× tip budget");
    }
    Ok(ranked
        + &headline(
            &sentence,
            "Median cost in billions of instructions over each check's recent runs.",
        )
        + &card("Costliest checks", "", &(list + &table(&head, &numbers))))
}

/// A build is paid once by the family that requested it. Divide that
/// charge by the measured runs in that family before ranking checks.
fn ranking(conn: &Connection, window: &Window) -> Result<String, ReadError> {
    let history = ignite_store::hub::fix_outcomes::history(conn)?;
    let count = super::inventory::episode_count(history);
    let owner = if conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('records') WHERE name='build_for')",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        "build_for"
    } else {
        "NULL"
    };
    let mut stmt=conn.prepare_cached(&format!("WITH runs AS (
          SELECT check_name,SUM(cpu_s) AS cpu,SUM(runs) AS n
          FROM check_run_days WHERE day>=?1 GROUP BY check_name),
        totals AS (
          SELECT c.family,SUM(r.n) AS n FROM checks c JOIN runs r ON r.check_name=c.name GROUP BY c.family),
        builds AS (
          SELECT {owner} AS family,SUM(cpu_s) AS cpu FROM records
          WHERE verb='build' AND at>=?2 AND {owner} IS NOT NULL GROUP BY {owner}),
        catches AS (
          SELECT o.check_name,{count} AS bugs FROM {history} o
          WHERE o.at>=?2 AND o.outcome='product' GROUP BY o.check_name),
        ranked AS (
          SELECT c.name,coalesce(k.bugs,0) AS bugs,r.cpu+coalesce(b.cpu*r.n/nullif(t.n,0),0) AS seconds
          FROM runs r JOIN checks c ON c.name=r.check_name JOIN totals t ON t.family=c.family
          LEFT JOIN builds b ON b.family=c.family LEFT JOIN catches k ON k.check_name=c.name)
        SELECT name,seconds,bugs FROM ranked WHERE seconds>0
        ORDER BY bugs=0 DESC,seconds/nullif(bugs,0) DESC,seconds DESC,name LIMIT ?3"))?;
    let result = stmt
        .query_map(
            rusqlite::params![window.since_day, window.since.to_string(), TOP as i64],
            |r| {
                let name: String = r.get(0)?;
                let hours = r.get::<_, f64>(1)? / 3600.;
                let bugs = r.get::<_, u32>(2)?;
                Ok(vec![
                    name,
                    number(hours),
                    bugs.to_string(),
                    if bugs > 0 {
                        number(hours / f64::from(bugs))
                    } else {
                        "–".to_owned()
                    },
                ])
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    if result.is_empty() {
        return Ok(String::new());
    }
    let mut visible = String::new();
    for row in &result {
        visible.push_str(&format!("<div class=\"c-checks-flaky-row c-checks-price\"><span class=\"c-checks-flaky-name\" title=\"{}\">{}</span> <span class=\"c-num\">{} h</span> <span>{} caught</span> <span>{} h/catch</span></div>",esc(&row[0]),esc(&row[0]),row[1],row[2],row[3]));
    }
    Ok(card(
        "CPU per unique product catch",
        "Runs share the measured cost of builds requested by their family. Checks without catches are shown first.",
        &(visible + &table(&["Check", "Core-h", "Catches", "Core-h per catch"], &result)),
    ))
}
