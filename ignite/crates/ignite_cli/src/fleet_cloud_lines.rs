//! The cloud sessions as `ignite fleet` prints them.

use std::fmt::Write as _;

use ignite_core::fleet::CloudPolicy;
use ignite_core::protocol::cloud::{
    CloudProvider, CloudStatus, MISROUTE_DAYS, session_url,
};

pub(super) fn cloud_lines(text: &mut String, policy: CloudPolicy, status: &CloudStatus) {
    let state = if policy.enabled { "on" } else { "off" };
    let counted = |provider, limit| {
        let (working, starting) = status.counts(provider);
        format!("{working} working, {starting} starting, limit {limit}")
    };
    // With one account, or a hub that reports no limits, every Claude session is `claude`'s.
    let claude = if status.accounts.is_empty() {
        counted(CloudProvider::Claude, policy.max_sessions)
    } else {
        let accounts = status.accounts.iter().map(|(account, limit)| {
            let (working, starting) = status.account_counts(account);
            let limit = limit.map_or_else(String::new, |limit| format!(", limit {limit}"));
            format!("{account} {working} working, {starting} starting{limit}")
        });
        accounts.collect::<Vec<_>>().join("; ")
    };
    let _ = writeln!(
        text,
        "  cloud: {state}, {claude}; codex: {}",
        counted(CloudProvider::Codex, policy.codex_sessions)
    );
    for session in &status.sessions {
        let _ = write!(text, "    {} since {}", session.ticket, session.since);
        if let Some(id) = &session.session {
            let _ = write!(text, ", {}", session_url(id));
        } else {
            text.push_str(if session.is_working() {
                ", preparing its checkout"
            } else {
                ", starting"
            });
            if let Some(step) = &session.progress_verb {
                let _ = write!(text, " ({step})");
            }
        }
        if let Some(account) = &session.account
            && !status.accounts.is_empty()
        {
            let _ = write!(text, ", account {account}");
        }
        if let Some(at) = session.last_post {
            let _ = write!(text, ", last post {at}");
        }
        text.push('\n');
    }
    for (index, launch) in status.waiting.iter().enumerate() {
        let _ = writeln!(
            text,
            "    waiting #{}: {} ({}) since {}",
            index + 1,
            launch.ticket,
            launch.provider.as_str(),
            launch.since
        );
    }
    if let Some((at, reason)) = &status.refusal {
        let _ = writeln!(text, "    Latest refusal: {reason} ({at})");
    }
    let misroutes = status.misroutes;
    let rate = misroutes.per_hundred().map_or_else(
        || "no claims".to_owned(),
        |rate| format!("{rate:.0} per 100 claims"),
    );
    let _ = writeln!(
        text,
        "    Misroutes over {MISROUTE_DAYS} days: {} of {} claims released with --needs ({rate})",
        misroutes.releases, misroutes.claims
    );
}
