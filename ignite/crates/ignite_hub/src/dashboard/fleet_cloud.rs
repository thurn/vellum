//! The Cloud section of the Fleet page: whether cloud sessions start, the sessions open now, the
//! latest reason dispatch started none, and how often cloud work turned out to need a capability
//! the cloud lacks. Each provider's session cap is in its own block ([`session_cap`]).

use ignite_core::fleet::{FleetView, MAX_CLOUD_SESSIONS};
use ignite_core::protocol::cloud::{CloudProvider, CloudStatus, MISROUTE_DAYS, session_url};
use ignite_core::time::Timestamp;

use super::attention::age;
use super::components::{self as c, esc};
use super::references::{display_id, ticket_url};

/// The section, or nothing when the hub has no `[pool.cloud]`.
pub(super) fn section(root: &str, view: &FleetView, editable: bool, now: Timestamp) -> String {
    let Some(status) = &view.cloud else {
        return String::new();
    };
    let enabled = view.settings.cloud().enabled;
    let body = format!(
        r#"<div class="c-fleet-cloud" data-fleet-cloud>{}</div>{}{}{}"#,
        controls(enabled, editable),
        sessions(root, status, now),
        waiting_launches(root, status, now),
        c::meta(&[
            ("Latest refusal".to_owned(), refusal(status, now)),
            (
                format!("Misroutes, {MISROUTE_DAYS} days"),
                misroutes(status)
            ),
        ]),
    );
    c::section("Cloud", &body, None, Some("cloud"), 2)
}

fn controls(enabled: bool, editable: bool) -> String {
    let state = if enabled { "On" } else { "Off" };
    let state = if editable {
        let checked = if enabled { " checked" } else { "" };
        format!(
            r#"<label class="c-fleet-switch"><input type="checkbox" role="switch" autocomplete="off" data-fleet-field="enabled" aria-label="Cloud enabled"{checked}>{state}</label>"#
        )
    } else {
        state.to_owned()
    };
    c::meta(&[("State".to_owned(), state)])
}

/// The cloud session cap of the provider `name`, with its open sessions, for its block in the
/// Providers section. `None` for a provider that starts no cloud sessions.
///
/// The caps of `claude` and `codex` are fields of the fleet's cloud policy, so their controls
/// carry `data-fleet-cloud`, which tells `fleet.js` to save them there. A further Claude
/// account's cap is a field of its provider setting.
pub(super) fn session_cap(name: &str, view: &FleetView, editable: bool) -> Option<String> {
    let status = view.cloud.as_ref()?;
    let policy = view.settings.cloud();
    let (cap, field, owner, (working, starting)) = if name == CloudProvider::Claude.as_str() {
        let counts = if status.accounts.is_empty() {
            status.counts(CloudProvider::Claude)
        } else {
            status.account_counts(name)
        };
        (
            policy.max_sessions,
            "max_sessions",
            " data-fleet-cloud",
            counts,
        )
    } else if name == CloudProvider::Codex.as_str() {
        let counts = status.counts(CloudProvider::Codex);
        (
            policy.codex_sessions,
            "codex_sessions",
            " data-fleet-cloud",
            counts,
        )
    } else {
        let cap = (*status.accounts.get(name)?)?;
        (cap, "cloud_sessions", "", status.account_counts(name))
    };
    let value = if editable {
        format!(
            r#"<div class="c-edit-form"{owner}><input type="number" autocomplete="off" data-fleet-field="{field}" aria-label="{} cloud session cap" min="0" max="{MAX_CLOUD_SESSIONS}" step="1" required value="{cap}"></div>"#,
            esc(name)
        )
    } else {
        cap.to_string()
    };
    Some(value + &c::muted(&format!("{working} working, {starting} starting")))
}

fn sessions(root: &str, status: &CloudStatus, now: Timestamp) -> String {
    let body = if status.sessions.is_empty() {
        c::empty("No cloud session is open.")
    } else {
        c::rows(status.sessions.iter().map(|session| {
            let ticket = session.ticket.as_str();
            let label = c::link(
                &ticket_url(root, ticket),
                &esc(&display_id(ticket)),
                None,
                "",
            );
            let link = session.session.as_deref().map_or_else(
                || {
                    c::muted(if session.is_working() {
                        "Preparing its checkout"
                    } else {
                        "Starting"
                    })
                },
                |id| c::link(&esc(&session_url(id)), &c::mono(id), None, ""),
            );
            let since = session.since.to_string();
            let post = session.last_post.map_or_else(
                || "no post yet".to_owned(),
                |at| format!("last post {} ago", age(now, Some(&at.to_string()))),
            );
            let account = session
                .account
                .as_deref()
                .filter(|_| !status.accounts.is_empty())
                .map_or_else(String::new, |account| {
                    c::muted(&format!(" · {}", esc(account)))
                });
            c::row(
                &(label + &c::muted(" · ") + &link + &account),
                &esc(&format!("{} old, {post}", age(now, Some(&since)))),
                None,
            )
        }))
    };
    c::subsection("Open sessions", &body, Some(status.sessions.len()), 3)
}

fn waiting_launches(root: &str, status: &CloudStatus, now: Timestamp) -> String {
    if status.waiting.is_empty() {
        return String::new();
    }
    let body = c::rows(status.waiting.iter().enumerate().map(|(index, launch)| {
        let ticket = launch.ticket.as_str();
        let label = c::link(
            &ticket_url(root, ticket),
            &esc(&display_id(ticket)),
            None,
            "",
        );
        let since = launch.since.to_string();
        c::row(
            &(c::muted(&format!("#{} · ", index + 1))
                + &label
                + &c::muted(&format!(" · {}", esc(launch.provider.as_str())))),
            &esc(&format!("waiting {}", age(now, Some(&since)))),
            None,
        )
    }));
    c::subsection("Waiting launches", &body, Some(status.waiting.len()), 3)
}

fn refusal(status: &CloudStatus, now: Timestamp) -> String {
    status.refusal.as_ref().map_or_else(
        || c::muted("None reported"),
        |(at, reason)| {
            format!(
                "{} (asked {} ago)",
                esc(reason),
                age(now, Some(&at.to_string()))
            )
        },
    )
}

fn misroutes(status: &CloudStatus) -> String {
    let misroutes = status.misroutes;
    misroutes.per_hundred().map_or_else(
        || c::muted("No cloud claims"),
        |rate| {
            format!(
                "{rate:.0} per 100 claims ({} of {} released with --needs)",
                misroutes.releases, misroutes.claims
            )
        },
    )
}
