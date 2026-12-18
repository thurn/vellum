//! Each family's record at the hub as tip verification reads it, kept for a while so that one
//! round reads it once.
//!
//! A train round scores its listed checks to choose its obligations, and then scores the checks
//! it asks the hub to admit, once for each slice of the hub's allowance. Each scoring read the
//! record of every family it named afresh, page by page (`/checks/stats`, 8,192 checks a page),
//! and a family such as `client-interface`, with about 300,000 checks, takes some 40 pages. On
//! release train 8 (December 17) the first macOS round sat in the second of those reads for
//! minutes after it had chosen its obligations. The record a tip reads is the family's as it
//! stood at the start of the day, with each check's newest result, which matters only once it is
//! hours old (`ignite_core::tipround::STALE_S`), so a copy read minutes earlier answers as well.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, PoisonError};

use ignite_core::config::Os;
use ignite_core::protocol::hub::CheckStatsReply;
use ignite_core::time::Timestamp;

use super::sources::{CheckHistory, TipView, stats_of};

/// How long a family's record read for a tip is used again. Far below the hours after which a
/// check's newest result counts as stale, and long enough to cover a round's selection and the
/// admission of its slices.
pub(crate) const KEEP_S: f64 = 20.0 * 60.0;

/// What a record was read for: the family, the areas the round's commits touch, the day whose
/// start the records stand at, and the platform whose newest results were added.
type Key = (String, Vec<String>, i64, Option<Os>);

/// The family records read for tips, with when each was read.
#[derive(Default)]
pub(crate) struct TipStats(Mutex<HashMap<Key, (Timestamp, CheckStatsReply)>>);

impl TipStats {
    /// Each family's record for `tip`: the copy read in the [`KEEP_S`] before `tip.now` when
    /// there is one, and otherwise read from `history` (see [`stats_of`]) and kept.
    pub(crate) fn read<'a>(
        &self,
        history: &dyn CheckHistory,
        families: impl Iterator<Item = &'a str>,
        areas: &[String],
        tip: TipView<'_>,
    ) -> BTreeMap<String, CheckStatsReply> {
        let key = |family: &str| {
            let platform = tip.platforms.get(family).copied().flatten();
            (family.to_owned(), areas.to_vec(), tip.day, platform)
        };
        let now = tip.now;
        let fresh = |at: &Timestamp| now.seconds_since(*at) < KEEP_S;
        let mut found = BTreeMap::new();
        let mut missing = Vec::new();
        {
            let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            for family in families {
                match kept.get(&key(family)) {
                    Some((at, reply)) if fresh(at) => {
                        found.insert(family.to_owned(), reply.clone());
                    }
                    _ => missing.push(family),
                }
            }
        }
        if missing.is_empty() {
            return found;
        }
        let read = stats_of(history, missing.into_iter(), areas, Some(tip));
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|_, (at, _)| fresh(at));
        for (family, reply) in &read {
            kept.insert(key(family), (now, reply.clone()));
        }
        found.extend(read);
        found
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ignite_core::protocol::builds::BuildReport;
    use ignite_core::protocol::hub::CheckFix;
    use ignite_core::traits::Result;

    use super::*;

    /// A hub that answers every family with an empty record and counts the reads.
    #[derive(Default)]
    struct Counted(AtomicUsize);

    impl CheckHistory for Counted {
        fn stats(&self, family: &str) -> Result<CheckStatsReply> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(CheckStatsReply {
                family: family.to_owned(),
                family_rate: 0.0,
                runs: None,
                checks: Vec::new(),
                startup_billions: None,
                startup_cpu_s: None,
            })
        }
        fn build_report(&self, _family: &str) -> Result<BuildReport> {
            Ok(BuildReport::default())
        }
        fn fix_outcomes(&self, _check: &str) -> Result<Vec<CheckFix>> {
            Ok(Vec::new())
        }
        fn product_fixes(&self) -> Result<Vec<CheckFix>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn a_family_record_is_read_once_per_keep_window_and_per_day() {
        let hub = Counted::default();
        let stats = TipStats::default();
        let platforms = HashMap::new();
        let start = Timestamp::EPOCH.plus_seconds(1_000.0);
        let read = |now: Timestamp, families: &[&str]| {
            let tip = TipView {
                day: now.days(),
                now,
                platforms: &platforms,
            };
            stats.read(&hub, families.iter().copied(), &[], tip).len()
        };
        // The selection reads both families; the admission of the obligations a minute later
        // needs only one of them, and reads nothing.
        assert_eq!(read(start, &["rust", "client-interface"]), 2);
        assert_eq!(read(start.plus_seconds(60.0), &["rust"]), 1);
        assert_eq!(hub.0.load(Ordering::SeqCst), 2);
        // Past the window the record is read again.
        assert_eq!(read(start.plus_seconds(KEEP_S + 1.0), &["rust"]), 1);
        assert_eq!(hub.0.load(Ordering::SeqCst), 3);
    }
}
