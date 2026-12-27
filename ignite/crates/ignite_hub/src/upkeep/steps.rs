//! Timing and error reporting for upkeep steps, including periodic database cleanup.

use std::time::{Duration, Instant};

use ignite_core::time::Timestamp;
use ignite_store::{Result, StoreError};
use rusqlite::Connection;

use super::UpkeepReport;

/// A step that takes this long is named on standard error. Writers wait at most 20 s for the
/// write lock (`ignite_store::hub::write_queue::WAIT`), so a step this slow that writes can
/// make them fail.
const SLOW_STEP: Duration = Duration::from_secs(2);

/// How many listing texts from before compression one pass compresses. A text can be 26 MB.
const TEXTS_COMPRESSED: usize = 50;

/// The pass's steps that delete rows older than any reader needs.
pub(super) fn delete_expired(
    conn: &Connection,
    now: Timestamp,
    steps: &mut Steps,
    report: &mut UpkeepReport,
) {
    steps.keep(
        "metrics::delete_expired",
        ignite_store::hub::metrics::delete_expired(conn, now)
            .map(|deleted| report.metrics_deleted = deleted),
    );
    steps.keep(
        "machine_snapshots::delete_expired",
        ignite_store::hub::machine_snapshots::delete_expired(conn, now).map(|_| ()),
    );
    steps.keep(
        "listings::prune",
        ignite_store::hub::listings::prune(conn).map(|_| ()),
    );
    steps.keep(
        "listing_frames::compress_texts",
        ignite_store::listing_frames::compress_texts(conn, TEXTS_COMPRESSED).map(|_| ()),
    );
    steps.keep(
        "train::retention::prune",
        ignite_store::hub::train::retention::prune(conn).map(|_| ()),
    );
    steps.keep(
        "machine_speeds::refresh",
        ignite_store::hub::machine_speeds::refresh(conn, now).map(|_| ()),
    );
    steps.keep(
        "startups::refresh",
        ignite_store::hub::startups::refresh(conn, now).map(|_| ()),
    );
    steps.keep(
        "verdict_ages::refresh",
        ignite_store::hub::verdict_ages::refresh(conn, now).map(|_| ()),
    );
    steps.keep(
        "transcripts::delete_expired",
        ignite_store::hub::transcripts::delete_expired(conn, now).map(|_| ()),
    );
    steps.keep(
        "results::prune",
        ignite_store::hub::results::prune(conn, now).map(|_| ()),
    );
    steps.keep(
        "check_run_days::prune",
        ignite_store::hub::check_run_days::prune(conn, now).map(|_| ()),
    );
    steps.keep(
        "replay_evidence::prune",
        ignite_store::hub::replay_evidence::prune(conn, now).map(|_| ()),
    );
    // After the deletions above, so the pages they freed go back to the filesystem.
    steps.keep(
        "compaction::release_free_pages",
        ignite_store::hub::compaction::release_free_pages(conn),
    );
    // After `fleet::lapse`, so a reservation that lapsed on this pass ends its tokens now.
    steps.keep(
        "cloud_tokens::revoke_unheld",
        ignite_store::hub::cloud_tokens::revoke_unheld(conn, now).map(|_| ()),
    );
    steps.keep(
        "cloud_tokens::delete_expired",
        ignite_store::hub::cloud_tokens::delete_expired(conn, now).map(|_| ()),
    );
}

/// The steps of one pass: the first error, and the steps that were slow. Each step runs while
/// its call to [`Steps::keep`] is built, so the time since the previous call is that step's. A
/// step that holds the write lock for long makes every other writer wait, so slow steps are
/// named on standard error.
pub(super) struct Steps {
    last: Instant,
    slow: Vec<String>,
    first_error: Option<StoreError>,
}

impl Steps {
    pub(super) fn new() -> Self {
        Steps {
            last: Instant::now(),
            slow: Vec::new(),
            first_error: None,
        }
    }

    /// Records the result of the step `step`, which just ended.
    pub(super) fn keep(&mut self, step: &str, result: Result<()>) {
        let took = self.last.elapsed();
        self.last = Instant::now();
        if took >= SLOW_STEP {
            self.slow
                .push(format!("{step} {:.1} s", took.as_secs_f64()));
        }
        if let Err(error) = result
            && self.first_error.is_none()
        {
            self.first_error = Some(error);
        }
    }

    /// Names the slow steps, and returns the first error.
    pub(super) fn finish(self) -> Result<()> {
        if !self.slow.is_empty() {
            eprintln!("ignite hub upkeep: slow steps: {}", self.slow.join(", "));
        }
        self.first_error.map_or(Ok(()), Err)
    }
}
