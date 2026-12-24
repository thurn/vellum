//! Each family's record at the hub as tip verification reads it, kept for a while so that
//! rounds close together read it once.
//!
//! A train round scores its listed checks to choose its obligations, and then scores the checks
//! it asks the hub to admit, once for each slice of the hub's allowance. Each scoring read the
//! record of every family it named afresh, page by page (`/checks/stats`, 8,192 checks a page),
//! and a family such as `client-interface`, with about 340,000 checks, takes some 42 pages of
//! about 4 seconds each on a loaded hub. On release train 8 (December 17) the first macOS round
//! sat in the second of those reads for minutes after it had chosen its obligations.
//!
//! Each round runs in a verb process of its own (see `tip::round`), so a copy kept only in
//! memory was gone by the next round. On release train 9 (December 18) the hub recut the train
//! on the same head after switching off its failures, and the first macOS round of the new
//! generation spent 8.3 of its 10.4 minutes choosing obligations, almost all of it reading
//! these records again, although it then ran no check. So the records are also kept on disk,
//! one file for each family, areas, day and platform, where the next round finds them.
//!
//! The record a tip reads is the family's as it stood at the start of the day, with each check's
//! newest result and whether the check is switched on. A copy up to [`KEEP_S`] old is used in
//! place of the hub's. Its newest results can only be older than the hub's, which makes a check
//! look stale sooner (`ignite_core::tipround::STALE_S`), so a check runs early and none is
//! skipped. The checks upkeep switches off for a train come with the train's lease, not with
//! these records (see `tip::train::switched_off`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use ignite_core::config::Os;
use ignite_core::hash;
use ignite_core::protocol::hub::CheckStatsReply;
use ignite_core::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::sources::{CheckHistory, TipView, slow_read, stats_of};

/// How long a family's record read for a tip is used again: long enough to cover a round's
/// selection and the admission of its slices, the next round on the same head, and a recut
/// (train 9's came 37 minutes after its previous round read the records), and far below the
/// hours after which a check's newest result counts as stale.
pub(crate) const KEEP_S: f64 = 60.0 * 60.0;

/// What a record was read for: the family, the areas whose runs it counts (one empty name for
/// none, see [`TipView::shares`]), the day whose start the records stand at, and the platform
/// whose newest results were added.
type Key = (String, Vec<String>, i64, Option<Os>);

/// One kept record in its file, with the key it was read for, so that two keys whose file
/// names collide never answer for each other.
#[derive(Serialize, Deserialize)]
struct Kept {
    key: Key,
    at: Timestamp,
    reply: Arc<CheckStatsReply>,
}

/// The family records read for tips, with when each was read.
#[derive(Default)]
pub(crate) struct TipStats {
    memory: Mutex<HashMap<Key, (Timestamp, Arc<CheckStatsReply>)>>,
    /// The folder that keeps them for later rounds; none keeps them in memory only.
    folder: OnceLock<PathBuf>,
    /// How many times a kept file was looked for, for the tests.
    #[cfg(test)]
    loads: std::sync::atomic::AtomicUsize,
}

impl super::Checks {
    /// Reads the record of every family a train round can list, for the areas of `changed`, as
    /// [`super::Checks::scoring`] will ask for them. A train round calls this while it lists. On
    /// release train 32 (December 23) the first macOS round read them once it had listed every
    /// family, and ran nothing for the nine minutes that took, almost all of them the 491 MB of
    /// `client-interface`.
    pub(crate) fn read_records(
        &self,
        ctx: &crate::server::Context,
        tree: &ignite_core::ids::TreeId,
        changed: &[String],
    ) -> ignite_core::traits::Result<()> {
        let (view, tree) = self.open(ctx, tree)?;
        let areas = super::plan::areas(changed, &tree.graph);
        let platforms: HashMap<String, Option<Os>> = view
            .families()
            .filter(|(_, family)| family.train_required())
            .map(|(name, family)| {
                let os = hash::platform(&family.platforms, view.settings.os);
                (name.to_owned(), os)
            })
            .collect();
        let now = ctx.clock.now();
        let tip = TipView {
            day: now.days(),
            now,
            clock: ctx.clock.as_ref(),
            shares: ctx.config.family_shares(),
            platforms: &platforms,
        };
        let families = platforms.keys().map(String::as_str);
        let _reading = crate::steps::during("reading the check records");
        self.tip_stats
            .read(self.history.as_ref(), families, &areas, tip);
        Ok(())
    }
}

impl TipStats {
    /// Keeps the records in `folder` as well, for the rounds after this one. Only the first
    /// call counts.
    pub(crate) fn keep_in(&self, folder: PathBuf) {
        let _ = self.folder.set(folder);
    }

    /// Each family's record for `tip`: the copy read in the [`KEEP_S`] before `tip.now` when
    /// there is one, in memory or on disk, and otherwise read from `history` (see [`stats_of`])
    /// and kept. It counts each check's runs in `areas`, or in none with [`TipView::shares`].
    pub(crate) fn read<'a>(
        &self,
        history: &dyn CheckHistory,
        families: impl Iterator<Item = &'a str>,
        areas: &[String],
        tip: TipView<'_>,
    ) -> BTreeMap<String, Arc<CheckStatsReply>> {
        // One empty area asks the hub for states and costs with no area counts.
        let none = [String::new()];
        let areas = if tip.shares { &none } else { areas };
        let key = |family: &str| {
            let platform = tip.platforms.get(family).copied().flatten();
            (family.to_owned(), areas.to_vec(), tip.day, platform)
        };
        let now = tip.now;
        let fresh = |at: &Timestamp| (0.0..KEEP_S).contains(&now.seconds_since(*at));
        // The scoring names a family once for each of its checks, so `client-interface` came
        // some 25,000 times. Each name loaded the family's kept file again (331 MB for
        // `client-interface`) or cloned its record from memory, and on release train 10
        // (December 18) every macOS round from 6:49 AM sat in this loop until it was ended
        // after 20 minutes without progress. Each family is looked up once.
        let families: BTreeSet<&str> = families.collect();
        let mut found = BTreeMap::new();
        let mut missing = Vec::new();
        {
            let mut memory = self.memory.lock().unwrap_or_else(PoisonError::into_inner);
            for family in families {
                let key = key(family);
                if let Some((_, reply)) = memory.get(&key).filter(|(at, _)| fresh(at)) {
                    found.insert(family.to_owned(), Arc::clone(reply));
                    continue;
                }
                let opened = tip.clock.now();
                let kept = self.load(&key);
                let seconds = tip.clock.now().seconds_since(opened);
                let checks = kept.as_ref().map_or(0, |kept| kept.reply.checks.len());
                if let Some(line) = slow_read(family, "the disk", seconds, checks) {
                    eprintln!("{line}");
                }
                if let Some(kept) = kept.filter(|kept| fresh(&kept.at)) {
                    found.insert(family.to_owned(), Arc::clone(&kept.reply));
                    memory.insert(key, (kept.at, kept.reply));
                } else {
                    missing.push(family);
                }
            }
        }
        if missing.is_empty() {
            return found;
        }
        let read = stats_of(history, missing.into_iter(), areas, Some(tip));
        let mut memory = self.memory.lock().unwrap_or_else(PoisonError::into_inner);
        memory.retain(|_, (at, _)| fresh(at));
        let mut saved = None;
        for (family, mut reply) in read {
            let key = key(&family);
            reply.share_texts();
            let reply = Arc::new(reply);
            saved = self.save(&key, now, &reply).or(saved);
            memory.insert(key, (now, Arc::clone(&reply)));
            found.insert(family, reply);
        }
        drop(memory);
        if let Some(saved) = saved {
            self.prune(&saved);
        }
        found
    }

    fn load(&self, key: &Key) -> Option<Kept> {
        #[cfg(test)]
        self.loads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let path = file(self.folder.get()?, key);
        let text = std::fs::read(path).ok()?;
        let mut kept = serde_json::from_slice::<Kept>(&text)
            .ok()
            .filter(|kept| kept.key == *key)?;
        Arc::make_mut(&mut kept.reply).share_texts();
        Some(kept)
    }

    /// Writes the record to a temporary file and renames it into place, so that a round reading
    /// it meanwhile sees the old copy or the new one. A failure is logged: the next round reads
    /// the hub instead. Returns the file written.
    fn save(&self, key: &Key, at: Timestamp, reply: &Arc<CheckStatsReply>) -> Option<PathBuf> {
        let folder = self.folder.get()?;
        let path = file(folder, key);
        let written = std::fs::create_dir_all(folder).and_then(|()| {
            let kept = Kept {
                key: key.clone(),
                at,
                reply: Arc::clone(reply),
            };
            let text = serde_json::to_vec(&kept).map_err(std::io::Error::other)?;
            let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::write(&temporary, text)?;
            std::fs::rename(&temporary, &path)
        });
        match written {
            Ok(()) => Some(path),
            Err(error) => {
                eprintln!(
                    "ignite: cannot keep the {} check records in {}: {error}",
                    key.0,
                    path.display()
                );
                None
            }
        }
    }

    /// Removes the files written more than twice [`KEEP_S`] before `saved`, which no round would
    /// use any more. Both times are the file system's, so no clock is read.
    fn prune(&self, saved: &Path) {
        let modified = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let (Some(newest), Some(entries)) = (
            modified(saved),
            self.folder.get().and_then(|f| std::fs::read_dir(f).ok()),
        ) else {
            return;
        };
        let limit = std::time::Duration::from_secs_f64(2.0 * KEEP_S);
        for entry in entries.flatten() {
            let path = entry.path();
            let old = modified(&path)
                .and_then(|at| newest.duration_since(at).ok())
                .is_some_and(|age| age > limit);
            if old {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

/// The file that keeps `key`'s record: the family's name with a hash of the whole key.
fn file(folder: &Path, key: &Key) -> PathBuf {
    let text = serde_json::to_string(key).unwrap_or_default();
    // FNV-1a, which stays the same from one build of Ignite to the next.
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let family: String = key
        .0
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    folder.join(format!("{family}-{hash:016x}.json"))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ignite_core::fakes::FakeClock;
    use ignite_core::ids::CheckName;
    use ignite_core::protocol::builds::BuildReport;
    use ignite_core::protocol::hub::{CheckFix, CheckState};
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
        fn states(&self, _: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>> {
            Ok(BTreeMap::new())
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
                clock: &FakeClock::new(now),
                shares: false,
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

    #[test]
    fn a_family_named_once_per_check_is_looked_up_once() {
        let folder = ignite_core::test_files::temp_dir().join("tip-records-repeated");
        let _ = std::fs::remove_dir_all(&folder);
        let hub = Counted::default();
        let platforms = HashMap::new();
        let start = Timestamp::EPOCH.plus_seconds(1_000.0);
        let round = |now: Timestamp| {
            let stats = TipStats::default();
            stats.keep_in(folder.clone());
            let tip = TipView {
                day: now.days(),
                now,
                clock: &FakeClock::new(now),
                shares: false,
                platforms: &platforms,
            };
            let families = std::iter::repeat_n("client-interface", 1_000).chain(["rust"]);
            let read = stats.read(&hub, families, &[], tip);
            (read.len(), stats.loads.load(Ordering::SeqCst))
        };
        assert_eq!(round(start), (2, 2));
        // A round past the window finds the kept files stale, and still opens each only once.
        assert_eq!(round(start.plus_seconds(KEEP_S + 1.0)), (2, 2));
        assert_eq!(hub.0.load(Ordering::SeqCst), 4);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_first_round_after_a_recut_on_the_same_head_reads_the_records_the_last_round_kept() {
        let folder = ignite_core::test_files::temp_dir().join("tip-records-recut");
        let _ = std::fs::remove_dir_all(&folder);
        let hub = Counted::default();
        let platforms = HashMap::from([("client-interface".to_owned(), Some(Os::Macos))]);
        let areas = vec!["app_client".to_owned()];
        let start = Timestamp::EPOCH.plus_seconds(1_000.0);
        // Each round is a process of its own, with nothing in memory from the round before.
        let round = |now: Timestamp, areas: &[String]| {
            let stats = TipStats::default();
            stats.keep_in(folder.clone());
            let tip = TipView {
                day: now.days(),
                now,
                clock: &FakeClock::new(now),
                shares: false,
                platforms: &platforms,
            };
            stats.read(&hub, ["rust", "client-interface"].into_iter(), areas, tip)
        };
        let first = round(start, &areas);
        assert_eq!(hub.0.load(Ordering::SeqCst), 2);
        // Train 9's recut began its first round 37 minutes after the round before it.
        let recut = round(start.plus_seconds(37.0 * 60.0), &areas);
        assert_eq!(recut, first);
        assert_eq!(hub.0.load(Ordering::SeqCst), 2);
        // A repair that changes other areas reads them afresh, and so does a round past the
        // window.
        round(start.plus_seconds(60.0), &["cards_2001".to_owned()]);
        assert_eq!(hub.0.load(Ordering::SeqCst), 4);
        round(start.plus_seconds(KEEP_S + 1.0), &areas);
        assert_eq!(hub.0.load(Ordering::SeqCst), 6);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
