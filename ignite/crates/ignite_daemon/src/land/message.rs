//! The `POST /landed` payload a landing sends once its push reached the remote.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::Landed;
use ignite_core::protocol::tickets::LandedWork;

use crate::server::Context;

/// Builds the `POST /landed` payload, marking any changed files outside `repository.test_paths`
/// whose diff between `onto` and `head` touched only test-only code (such as Rust `#[cfg(test)]`
/// items), naming in `switch_on` the ticket's switched-off checks that its gate passed, and, for
/// a ticket a tip round reverted, whether `head` holds the reverted work again.
#[allow(clippy::too_many_arguments)]
pub(super) fn landed_message(
    ctx: &Context,
    ticket: ignite_core::ids::TicketId,
    session: ignite_core::ids::SessionId,
    onto: &Commit,
    head: &Commit,
    work: LandedWork,
    fresh: bool,
    switch_on: Vec<CheckName>,
    retire: Vec<CheckName>,
    still_failing: Vec<CheckName>,
    gate_failures: Vec<CheckName>,
) -> Landed {
    let test_paths = &ctx.config.repository.test_paths;
    let matches = |patterns: &[String], file: &str| {
        patterns
            .iter()
            .any(|pattern| ignite_core::inputs::path_matches(pattern, file))
    };
    let harness_paths = &ctx.config.repository.harness_paths;
    let harness_files: Vec<String> = work
        .files
        .iter()
        .filter(|file| matches(harness_paths, file))
        .cloned()
        .collect();
    let candidates: Vec<String> = work
        .files
        .iter()
        .filter(|file| !matches(test_paths, file) && !matches(harness_paths, file))
        .cloned()
        .collect();
    let test_only_files = if candidates.is_empty() {
        Vec::new()
    } else {
        match ctx.git.test_only_files(onto, head, &candidates) {
            Ok(found) => found,
            Err(error) => {
                eprintln!("ignite: could not inspect diff for test-only changes: {error}");
                Vec::new()
            }
        }
    };
    let restores_revert = super::recovery::restores_revert(ctx, &ticket, onto, head);
    Landed {
        ticket,
        machine: ctx.machine.clone(),
        session,
        work,
        fresh,
        pressure: None,
        defer_successor: false,
        test_only_files,
        harness_files,
        switch_on,
        retire,
        still_failing,
        gate_failures,
        cloud_gate: None,
        release: None,
        restores_revert,
    }
}
