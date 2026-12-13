//! Repairs counted at ticket close, and build CPU grouped by the reason a
//! daemon requested the product. Both use the page's selected time window.

use ignite_core::protocol::builds::{BuildReport, Repairs};
use ignite_core::time::Timestamp;
use ignite_store::hub::build_report::{self, Scope};
use rusqlite::{Connection, params};

use super::{Window, card, headline};
use crate::dashboard::components::{self as c, esc};
use crate::dashboard::data::ReadError;
use crate::routes::dispatch;

/// The fleet section has the same signature as every other Checks fragment.
#[allow(clippy::needless_pass_by_value)]
pub fn part(conn: &Connection, window: Window, now: Timestamp) -> Result<String, ReadError> {
    panels(conn, None, &window, now)
}

pub(super) fn panels(
    conn: &Connection,
    family: Option<&str>,
    window: &Window,
    now: Timestamp,
) -> Result<String, ReadError> {
    let history = ignite_store::hub::fix_outcomes::history(conn)?;
    let mut query = conn.prepare_cached(&format!(
        "SELECT source, outcome, COUNT(*) FROM {history}
         WHERE at BETWEEN ?1 AND ?2 AND (?3 IS NULL OR
           substr(check_name,1,instr(check_name,':')-1) = ?3)
         GROUP BY source, outcome",
    ))?;
    let mut repairs = Repairs::default();
    let mut rows = query.query(params![window.since.to_string(), now.to_string(), family])?;
    while let Some(row) = rows.next()? {
        repairs.add(
            &row.get::<_, String>(0)?,
            &row.get::<_, String>(1)?,
            row.get(2)?,
        );
    }
    let scope = match family {
        Some(name) => Scope::Family(dispatch::family_products(conn, name)?),
        None => Scope::Fleet,
    };
    let builds = build_report::read(conn, window.since, now, scope)?;
    let title = if family.is_none() {
        headline(
            "Repairs before and after landing",
            "Each check counts once per ticket close at each stage. Flaky investigations and harness repairs are excluded.",
        )
    } else {
        String::new()
    };
    let stages = [("Gate", repairs.gate), ("Candidate", repairs.candidate)];
    let rows = stages
        .into_iter()
        .map(|(name, c)| row(name, c.product, &c.test_only.to_string(), None))
        .collect::<String>();
    let fixes = card(
        "Product catches and test-only repairs",
        "The gate runs before landing. A candidate is checked after landing.",
        &table(["Stage", "Product", "Test-only"], &rows),
    );
    Ok(format!(
        "{title}<div class=\"c-checks-cards\">{fixes}{}</div>",
        costs(&builds, family.is_some())
    ))
}

fn costs(builds: &BuildReport, family: bool) -> String {
    let sub = if !family {
        "All products. Older builds may have no recorded reason.".to_owned()
    } else if builds.products.is_empty() {
        "No products recorded for this family.".to_owned()
    } else {
        format!(
            "Other checks can share these products. {}",
            builds.products.join(", ")
        )
    };
    let rows = builds
        .reasons
        .iter()
        .map(|r| {
            row(
                &r.reason,
                r.builds,
                &format!("{:.2}", r.cpu_s),
                r.recent_operation_id.as_deref(),
            )
        })
        .collect::<String>();
    let body = if rows.is_empty() {
        c::empty("No builds recorded in this window.")
    } else {
        table(["Reason", "Builds", "CPU s"], &rows)
    };
    card("Build CPU by reason", &sub, &body)
}

fn row(name: &str, count: u32, value: &str, operation: Option<&str>) -> String {
    let example = operation.map_or_else(String::new, |id| format!(
        r#"<div class="c-muted c-checks-operation">Recent operation ID example<br><code>{}</code></div>"#,
        esc(id)
    ));
    format!(
        r#"<tr><th scope="row">{}{example}</th><td class="c-num">{count}</td><td class="c-num">{value}</td></tr>"#,
        esc(name)
    )
}

fn table([a, b, c]: [&str; 3], rows: &str) -> String {
    format!(
        r#"<div class="c-table"><table class="c-checks-table"><thead><tr><th>{a}</th><th class="c-num">{b}</th><th class="c-num">{c}</th></tr></thead><tbody>{rows}</tbody></table></div>"#
    )
}
