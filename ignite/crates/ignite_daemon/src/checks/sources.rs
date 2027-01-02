//! What the check runner reads besides the traits in [`crate::server::Context`]: facts about a
//! build tree ([`TreeSource`]) and each check's record at the hub ([`CheckHistory`]), with their
//! real implementations.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TreeId};
use ignite_core::inputs::CrateGraph;
use ignite_core::protocol::hub::{
    CHECK_COST_PAGE_SIZE, CHECK_STATS_PAGE_SIZE, CheckFix, CheckState, CheckStates, CheckStatsPage,
    CheckStatsReply, MAX_BODY_BYTES,
};
use ignite_core::score::{self, ProductCatch};
use ignite_core::traits::{Clock, Error, Result};
use ignite_git::changed::{self, WorktreeChanges};

use super::gate_history::{Deadline, Pace};
use crate::build::{CargoScope, DirectoryTrees, TreeFacts};

/// How long a request for a family's record may take before it counts as unreachable. This is
/// the hub client's own limit.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// What the check runner needs to know about build trees.
pub trait TreeSource: Send + Sync {
    /// The tree whose working directory holds `cwd`, if any does.
    fn tree_of(&self, cwd: &Path) -> Option<TreeId>;
    /// The tree's working directory.
    fn path(&self, tree: &TreeId) -> Option<PathBuf>;
    /// The compiler selected in this tree, or `None` from sources without a checkout, which use
    /// the runner's version. A compiler that cannot be read is an error, so that nothing in the
    /// tree is keyed.
    fn toolchain(&self, _path: &Path) -> Result<Option<String>> {
        Ok(None)
    }
    /// Every file git tracks in the tree, relative to it with `/` separators.
    fn tracked(&self, path: &Path) -> Result<Vec<String>>;
    /// The packages of the Cargo workspaces the command can use.
    fn crate_graph(
        &self,
        path: &Path,
        tracked: &[String],
        scope: &CargoScope,
    ) -> Result<CrateGraph>;
    /// The commit the tree's branch is at.
    fn head(&self, path: &Path) -> Result<Commit>;
    /// The paths the tree changes since its branch left `base` (such as `origin/staging`),
    /// uncommitted edits and new files included.
    fn changes(&self, path: &Path, base: &str) -> Result<WorktreeChanges>;
}

impl TreeSource for DirectoryTrees {
    fn tree_of(&self, cwd: &Path) -> Option<TreeId> {
        crate::trees::root::tree_at(
            &self
                .db
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            cwd,
        )
    }

    fn path(&self, tree: &TreeId) -> Option<PathBuf> {
        TreeFacts::path(self, tree)
    }

    fn toolchain(&self, path: &Path) -> Result<Option<String>> {
        crate::toolchains::selected(path).map(Some)
    }

    fn tracked(&self, path: &Path) -> Result<Vec<String>> {
        TreeFacts::tracked(self, path)
    }

    fn crate_graph(
        &self,
        path: &Path,
        tracked: &[String],
        scope: &CargoScope,
    ) -> Result<CrateGraph> {
        TreeFacts::crate_graph(self, path, tracked, scope)
    }

    fn head(&self, path: &Path) -> Result<Commit> {
        ignite_git::refs::head(path)
    }

    fn changes(&self, path: &Path, base: &str) -> Result<WorktreeChanges> {
        changed::worktree(path, base)
    }
}

/// Each check's runs, failures and costs, as the hub keeps them.
pub trait CheckHistory: Send + Sync {
    /// `GET /checks/stats?family=`.
    fn stats(&self, family: &str) -> Result<CheckStatsReply>;

    /// Whether each of `checks` is switched on, without reading their families' records. A check
    /// the hub does not know is left out.
    fn states(&self, checks: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>>;

    fn retired(&self, _family: &str) -> Result<ignite_core::protocol::hub::retired::Page> {
        Ok(ignite_core::protocol::hub::retired::Page::default())
    }

    fn stage_history(&self, _family: &str) -> Option<score::shares::StageHistory> {
        None
    }

    /// The build CPU of products used by the family, shared with other checks.
    fn build_report(&self, family: &str) -> Result<ignite_core::protocol::builds::BuildReport>;

    /// `GET /checks/fix-outcomes?check=`.
    fn fix_outcomes(&self, check: &str) -> Result<Vec<CheckFix>>;

    /// `GET /checks/fix-outcomes?outcome=product`.
    fn product_fixes(&self) -> Result<Vec<CheckFix>>;

    /// The records of `family`'s checks that are switched off or not reused. An older hub also
    /// sends those that are switched on, so read each record's state. A check left out is on.
    fn not_on(&self, family: &str) -> Result<CheckStatsReply> {
        self.stats_in(family, &[String::new()])
    }

    /// [`CheckHistory::stats`] with each check's runs and failures in `areas` only, or in every
    /// area when `areas` is empty. The family's failure rate still counts every area. The gate
    /// scores a check by the areas its change touches, and the `rust` family's record in every
    /// area was 10 MB, which took the hub 14 s to send.
    fn stats_in(&self, family: &str, areas: &[String]) -> Result<CheckStatsReply> {
        let mut reply = self.stats(family)?;
        if !areas.is_empty() {
            for check in &mut reply.checks {
                check.areas.retain(|a| areas.contains(&a.area));
            }
        }
        Ok(reply)
    }

    /// After a failed scoring read has used a full request timeout, later passes of the
    /// same landing score without it. A quick failure can still be retried.
    fn scoring_timeout(&self) -> Duration {
        REQUEST_TIMEOUT
    }

    /// [`CheckHistory::stats_in`] for a gate, which scores without a record it could not read
    /// by `deadline`. A cloud session also limits each family's pages.
    fn stats_by(
        &self,
        family: &str,
        areas: &[String],
        deadline: Deadline<'_>,
    ) -> Result<CheckStatsReply> {
        let _ = deadline;
        self.stats_in(family, areas)
    }

    /// [`CheckHistory::stats_in`] as the record stood at the start of `day` (days since the Unix
    /// epoch), which tip verification scores from so that a round's own results do not reorder
    /// the next round's selection the same day. Each check's `last_result` is its newest result
    /// on `platform` (`None` for a portable check), read as it is now. A history that keeps no
    /// such record answers with the current one and no newest results.
    fn stats_in_day(
        &self,
        family: &str,
        areas: &[String],
        day: i64,
        platform: Option<Os>,
    ) -> Result<CheckStatsReply> {
        let _ = (day, platform);
        self.stats_in(family, areas)
    }
}

/// How tip verification reads the hub's records (see [`CheckHistory::stats_in_day`]).
#[derive(Clone, Copy)]
pub(crate) struct TipView<'a> {
    /// Days since the Unix epoch: the records as they stood at the start of that day.
    pub day: i64,
    /// When the round reads them, which says whether a copy read earlier is still used (see
    /// `tip_stats`).
    pub now: ignite_core::time::Timestamp,
    /// Times each family's read, so that a slow one is logged by name (see [`slow_read`]).
    pub clock: &'a dyn Clock,
    /// Whether the scores rank checks by [`score::shares`], which reads each check's cost and
    /// the family's totals but never its runs in each area. The records are then read without
    /// area counts, which were most of the 525 MB record of a family with 327,000 checks.
    pub shares: bool,
    /// The platform of each family's checks in the round, whose newest results the hub adds.
    /// A family that is not here is read as portable.
    pub platforms: &'a HashMap<String, Option<Os>>,
}

/// Reads check records as tip verification does, which keeps them for its next scoring, and
/// uses only product catches in their failure counts. The kept ones stay as they were read, so the
/// caller's copies last only while it scores.
pub(super) fn tip_scoring_stats<'a>(
    checks: &super::Checks,
    families: impl Iterator<Item = &'a str>,
    areas: &[String],
    catches: &[ProductCatch],
    tip: TipView<'_>,
) -> BTreeMap<String, Arc<CheckStatsReply>> {
    let mut stats = checks
        .tip_stats
        .read(checks.history.as_ref(), families, areas, tip);
    for reply in stats.values_mut() {
        score::use_product_catches(Arc::make_mut(reply), catches, areas);
    }
    stats
}

/// How long a family's record may take to read before tip verification logs it.
const SLOW_READ_S: f64 = 10.0;

/// The log line for a family's record of `checks` checks that took `seconds` to read `from` the
/// hub or the disk, when that is over [`SLOW_READ_S`]. On December 23 a round of release train
/// 31 spent 19.4 minutes reading 18 families' records, and nothing said which one was slow.
pub(super) fn slow_read(family: &str, from: &str, seconds: f64, checks: usize) -> Option<String> {
    (seconds > SLOW_READ_S).then(|| {
        format!(
            "ignite: the record of {family} took {seconds:.0} s to read from {from} \
             ({checks} checks)"
        )
    })
}

/// Most concurrent family-history reads one gate runs at once, so a landing with dozens of
/// families does not flood the hub's cloud listener with 20+ simultaneous requests.
const MAX_CONCURRENT_STATS: usize = 6;

/// Each family's record at the hub with the runs and failures in `areas` only (see
/// [`CheckHistory::stats_in`]), asked in bounded parallel. A family the hub gave no record for is
/// left out. Asked one after another, the 30 families of one gate took 85 s.
/// With `tip`, each record is as tip verification reads it ([`CheckHistory::stats_in_day`]).
pub(crate) fn stats_of<'a>(
    history: &dyn CheckHistory,
    families: impl Iterator<Item = &'a str>,
    areas: &[String],
    tip: Option<TipView<'_>>,
) -> BTreeMap<String, CheckStatsReply> {
    read_in_parallel(families, |family| match tip {
        Some(tip) => {
            let asked = tip.clock.now();
            let platform = tip.platforms.get(family).copied().flatten();
            let reply = history.stats_in_day(family, areas, tip.day, platform);
            let seconds = tip.clock.now().seconds_since(asked);
            let checks = reply.as_ref().map_or(0, |reply| reply.checks.len());
            if let Some(line) = slow_read(family, "the hub", seconds, checks) {
                eprintln!("{line}");
            }
            reply
        }
        None => history.stats_in(family, areas),
    })
}

/// The workers enter the calling activity so a slow page names its request. Overlapping
/// requests share one clock and only the innermost wait is charged at any instant.
pub(super) fn read_in_parallel<'a>(
    families: impl Iterator<Item = &'a str>,
    read: impl Fn(&str) -> Result<CheckStatsReply> + Sync,
) -> BTreeMap<String, CheckStatsReply> {
    let families: Vec<&str> = families.collect::<BTreeSet<&str>>().into_iter().collect();
    let activity = crate::steps::current();
    let workers = families.len().min(MAX_CONCURRENT_STATS);
    let queue: std::sync::Mutex<Vec<&str>> = std::sync::Mutex::new(families);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                let (queue, read, activity) = (&queue, &read, &activity);
                scope.spawn(move || {
                    let _entered = activity.as_ref().map(crate::steps::Activity::enter);
                    let mut out = Vec::new();
                    loop {
                        let family = queue
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .pop();
                        let Some(family) = family else {
                            break;
                        };
                        out.push((family, read(family)));
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|thread| thread.join().unwrap_or_default())
            .filter_map(|(family, reply)| match reply {
                Ok(reply) => Some((family.to_owned(), reply)),
                Err(error) => {
                    eprintln!("ignite: no check history for {family}: {error}");
                    None
                }
            })
            .collect()
    })
}

impl super::Checks {
    /// The fixes the hub recorded for `check` in the last 30 days, regression fixes with the
    /// first bad commit and the commit that fixed it (see [`CheckHistory::fix_outcomes`]).
    pub(crate) fn fix_outcomes(&self, check: &str) -> Result<Vec<CheckFix>> {
        self.history.fix_outcomes(check)
    }
}

/// The hub's record of checks, read over HTTP.
#[derive(Clone, Debug)]
pub struct HubHistory {
    /// `<url>/<project>/api`.
    pub base: String,
    pub token: String,
}

/// `text` percent-encoded for a query parameter.
pub(crate) fn encoded(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// The most bytes of check names in one request for their states. The hub refuses a request whose
/// head is over 16 KiB.
const STATES_QUERY_BYTES: usize = 8 * 1024;

/// Reads whether each of `checks` is switched on, in as few requests as their names fit in. A
/// hub from before `check=` reads the family's record instead, so each request also names a
/// family and one row: that hub's reply is short and is an error here, not an answer.
pub(crate) fn read_states(
    checks: &BTreeSet<CheckName>,
    get: impl Fn(&str) -> Result<CheckStates>,
) -> Result<BTreeMap<CheckName, CheckState>> {
    let mut states = BTreeMap::new();
    let mut names = checks.iter().peekable();
    while let Some(first) = names.peek() {
        let mut path = format!("/checks/stats?family={}&limit=1", encoded(first.family()));
        let start = path.len();
        while let Some(name) = names.peek() {
            let next = format!("&check={}", encoded(name.as_str()));
            if path.len() > start && path.len() + next.len() > STATES_QUERY_BYTES {
                break;
            }
            path.push_str(&next);
            names.next();
        }
        states.extend(get(&path)?.states);
    }
    Ok(states)
}

pub(crate) fn read_retired(
    family: &str,
    mut get: impl FnMut(&str) -> Result<ignite_core::protocol::hub::retired::Page>,
) -> Result<ignite_core::protocol::hub::retired::Page> {
    let mut ledger = ignite_core::protocol::hub::retired::Page::default();
    let mut after = String::new();
    loop {
        let page = get(&format!(
            "/checks/stats?family={}&retired=1&after={}",
            encoded(family),
            encoded(&after)
        ))?;
        ledger.names.extend(page.names);
        ledger.signatures.extend(page.signatures);
        let Some(next) = page.next else {
            return Ok(ledger);
        };
        if next <= after {
            return Err(ignite_core::traits::Error::Io(
                "retirement page repeated".into(),
            ));
        }
        after = next;
    }
}

impl CheckHistory for HubHistory {
    fn build_report(&self, family: &str) -> Result<ignite_core::protocol::builds::BuildReport> {
        self.get(&format!(
            "{}/checks/builds?family={}",
            self.base,
            encoded(family)
        ))
    }

    fn states(&self, checks: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>> {
        read_states(checks, |path| self.get(&format!("{}{path}", self.base)))
    }

    fn retired(&self, family: &str) -> Result<ignite_core::protocol::hub::retired::Page> {
        read_retired(family, |path| self.get(&format!("{}{path}", self.base)))
    }

    fn stage_history(&self, family: &str) -> Option<score::shares::StageHistory> {
        self.get(&format!(
            "{}/checks/stats?family={}&stage_history=1",
            self.base,
            encoded(family)
        ))
        .ok()
    }

    fn stats(&self, family: &str) -> Result<CheckStatsReply> {
        self.stats_in(family, &[])
    }

    fn stats_in(&self, family: &str, areas: &[String]) -> Result<CheckStatsReply> {
        read_stats(family, areas, None, |path| {
            self.get(&format!("{}{path}", self.base))
        })
    }

    fn not_on(&self, family: &str) -> Result<CheckStatsReply> {
        read_not_on(family, |path| self.get(&format!("{}{path}", self.base)))
    }

    fn stats_by(
        &self,
        family: &str,
        areas: &[String],
        deadline: Deadline<'_>,
    ) -> Result<CheckStatsReply> {
        read_by(family, areas, deadline, |path, timeout| {
            self.get_within(&format!("{}{path}", self.base), timeout)
        })
    }

    fn stats_in_day(
        &self,
        family: &str,
        areas: &[String],
        day: i64,
        platform: Option<Os>,
    ) -> Result<CheckStatsReply> {
        read_stats(family, areas, Some((day, platform)), |path| {
            self.get(&format!("{}{path}", self.base))
        })
    }

    fn fix_outcomes(&self, check: &str) -> Result<Vec<CheckFix>> {
        self.get(&format!(
            "{}/checks/fix-outcomes?include_gate=1&check={}",
            self.base,
            encoded(check)
        ))
    }

    fn product_fixes(&self) -> Result<Vec<CheckFix>> {
        self.get(&format!(
            "{}/checks/fix-outcomes?outcome=product",
            self.base
        ))
    }
}

/// [`read_stats`] until `deadline`: each request may take what is left of it, at most
/// [`REQUEST_TIMEOUT`], and no page is asked for after it. A record that is not complete by then
/// is an error, and so is one whose pages come too slowly to be complete by then (see [`Pace`]).
pub(crate) fn read_by(
    family: &str,
    areas: &[String],
    deadline: Deadline<'_>,
    get: impl Fn(&str, Duration) -> Result<CheckStatsPage>,
) -> Result<CheckStatsReply> {
    let pace = std::cell::RefCell::new(Pace::new(deadline));
    let spent = || {
        Error::Unreachable(format!(
            "the gate's time for check history ran out reading {family}, after {} pages",
            pace.borrow().pages
        ))
    };
    read_stats(family, areas, None, |path| {
        let left = deadline.remaining().ok_or_else(spent)?;
        if pace.borrow().is_hopeless() {
            return Err(Error::Unreachable(format!(
                "the record of {family} comes too slowly to be read whole in the gate's time, \
                 after {} pages",
                pace.borrow().pages
            )));
        }
        pace.borrow_mut().asks();
        match get(path, left.min(REQUEST_TIMEOUT)) {
            Ok(read) => {
                pace.borrow_mut().read(read.reply.checks.len());
                Ok(read)
            }
            Err(_) if deadline.remaining().is_none() => Err(spent()),
            Err(error) => Err(error),
        }
    })
}

/// Reads the checks of `family` that are not switched on (see [`CheckHistory::not_on`]). It asks
/// for no area counts either, which keeps the pages small on a hub that ignores `not_on`.
pub(crate) fn read_not_on(
    family: &str,
    get: impl Fn(&str) -> Result<CheckStatsPage>,
) -> Result<CheckStatsReply> {
    read_stats(family, &[String::new()], None, |path| {
        get(&format!("{path}&not_on=1"))
    })
}

/// Reads all pages with the requested areas and keeps the summary from the first page. With
/// `tip`, the records are as they stood at the start of its day, with each check's newest
/// result on its platform (see [`CheckHistory::stats_in_day`]).
pub(crate) fn read_stats(
    family: &str,
    areas: &[String],
    tip: Option<(i64, Option<Os>)>,
    get: impl Fn(&str) -> Result<CheckStatsPage>,
) -> Result<CheckStatsReply> {
    // Older hubs clamp the requested limit. Follow their cursors regardless of page size.
    let limit = if tip.is_none() && areas == [""] {
        CHECK_COST_PAGE_SIZE
    } else {
        CHECK_STATS_PAGE_SIZE
    };
    // Ask for zstd-compressed pages. Uncompressed `/checks/stats` pages are ~1.96 MB each; on
    // January 2, 2027 reading 1,633,823 `script` checks (372 MB) over Tailscale took multivac
    // 958 to 1,045 s and 188,005 `oracle` checks (42 MB) took 127 s, stalling sweeps until the
    // next train cut. Older hubs ignore `zstd=1` and return plain JSON.
    let mut path = format!(
        "/checks/stats?family={}&limit={limit}&zstd=1",
        encoded(family)
    );
    for area in areas {
        path.push_str("&area=");
        path.push_str(&encoded(area));
    }
    if let Some((day, platform)) = tip {
        path.push_str("&day=");
        path.push_str(&day.to_string());
        path.push_str("&platform=");
        path.push_str(platform.map_or("", Os::as_str));
    }

    let mut number = 0;
    let mut fetch = |path: &str| {
        // A sweep of deferred checks stops for a train, and a large record has 170 pages.
        if tip.is_some() && crate::steps::stop_requested() {
            return Err(Error::Unreachable(format!(
                "the round stopped while it read {family}, after {number} pages"
            )));
        }
        number += 1;
        let _waiting = crate::steps::waiting(format!(
            "the hub for GET /checks/stats ({family}, page {number})"
        ));
        get(path)
    };
    let first = fetch(&path)?;
    let mut reply = first.reply;
    let mut next = first.next_after;
    while let Some(after) = next {
        if reply.checks.last().is_none_or(|row| row.check != after) {
            return Err(Error::Invalid(format!(
                "invalid history cursor for {family}"
            )));
        }
        let page = fetch(&format!("{path}&after={}", encoded(after.as_str())))?;
        if page.reply.family != family
            || page
                .reply
                .checks
                .first()
                .is_some_and(|row| row.check <= after)
            || page
                .next_after
                .as_ref()
                .is_some_and(|cursor| *cursor <= after)
        {
            return Err(Error::Invalid(format!(
                "invalid history page after {after}"
            )));
        }
        reply.checks.extend(page.reply.checks);
        next = page.next_after;
    }
    Ok(reply)
}

impl HubHistory {
    fn get<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T> {
        self.get_within(url, REQUEST_TIMEOUT)
    }

    fn get_within<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        timeout: Duration,
    ) -> Result<T> {
        // Share connections across pages and keep the timeout per request.
        static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
            ureq::Agent::new_with_config(
                ureq::Agent::config_builder()
                    .timeout_global(Some(REQUEST_TIMEOUT))
                    .build(),
            )
        });
        let mut response = AGENT
            .get(url)
            .config()
            .timeout_global(Some(timeout))
            .build()
            .header("Authorization", &format!("Bearer {}", self.token))
            .call()
            .map_err(|e| Error::Unreachable(e.to_string()))?;
        // An older hub may still send a whole family's history in one reply.
        let bytes = response
            .body_mut()
            .with_config()
            .limit(MAX_BODY_BYTES)
            .read_to_vec()
            .map_err(|e| Error::Unreachable(e.to_string()))?;
        let bytes = crate::hubclient::listing_parts::unpack_zstd(bytes, url)?;
        serde_json::from_slice(&bytes).map_err(|e| Error::Invalid(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use ignite_core::protocol::hub::{AreaStats, CheckStats};

    use super::*;
    use crate::hubclient::tests::FakeHttpHub;

    #[test]
    fn scoring_reads_the_history_of_a_large_family() {
        let counts = (0..8)
            .map(|i| AreaStats {
                area: format!("package_{i}"),
                runs: 20,
                failures: 1,
            })
            .collect::<Vec<_>>();
        let reply = CheckStatsReply {
            family: "replay".to_owned(),
            family_rate: 0.05,
            runs: Some(4_800_000),
            checks: (0..2)
                .map(|i| CheckStats {
                    last_result: None,
                    check: format!("replay:scenario-{i}/answer/you/852x393@3")
                        .parse()
                        .unwrap(),
                    family: "replay".into(),
                    state: CheckState::On,
                    areas: counts.clone(),
                    median_cost: Some(1.0),
                    unit: "instructions".into(),
                })
                .collect(),
            startup_billions: None,
            startup_cpu_s: None,
        };
        // The regression was the HTTP client's 10 MiB body limit. JSON whitespace
        // puts the two check rows past that limit.
        let mut body = " ".repeat(10 * 1024 * 1024);
        body.push_str(&serde_json::to_string(&reply).unwrap());
        let hub = FakeHttpHub::start(move |_, _, _| (200, body.clone()));
        let history = HubHistory {
            base: format!("http://127.0.0.1:{}/test/api", hub.port),
            token: "secret".to_owned(),
        };
        let areas = counts
            .into_iter()
            .map(|count| count.area)
            .collect::<Vec<_>>();
        let scored = stats_of(&history, ["replay"].into_iter(), &areas, None);
        assert_eq!(scored.get("replay"), Some(&reply));
    }

    /// `client-interface` has 498,000 checks, of which three were switched off on December 30,
    /// 2026. Reading them all took 16 pages.
    #[test]
    fn a_familys_states_are_asked_for_without_the_checks_that_are_on() {
        let asked = std::cell::RefCell::new(Vec::new());
        let reply = read_not_on("client-interface", |path| {
            asked.borrow_mut().push(path.to_owned());
            Ok(CheckStatsPage {
                reply: CheckStatsReply {
                    family: "client-interface".to_owned(),
                    family_rate: 0.0,
                    runs: None,
                    checks: Vec::new(),
                    startup_billions: None,
                    startup_cpu_s: None,
                },
                next_after: None,
            })
        });
        assert!(reply.unwrap().checks.is_empty());
        let asked = asked.into_inner();
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert!(asked[0].ends_with("&not_on=1"), "{asked:?}");
    }

    /// Serves each request with `answer` and collects the paths asked for.
    fn states_from(
        checks: &BTreeSet<CheckName>,
        answer: impl Fn(&str) -> String,
    ) -> (Result<BTreeMap<CheckName, CheckState>>, Vec<String>) {
        let asked = std::cell::RefCell::new(Vec::new());
        let states = read_states(checks, |path| {
            asked.borrow_mut().push(path.to_owned());
            serde_json::from_str(&answer(path)).map_err(|e| Error::Invalid(e.to_string()))
        });
        (states, asked.into_inner())
    }

    #[test]
    fn states_of_many_checks_are_asked_by_name_within_the_hubs_request_size() {
        let checks: BTreeSet<CheckName> = (0..400)
            .map(|i| {
                format!("replay:scenario-{i:03}/answer/you/852x393@3")
                    .parse()
                    .unwrap()
            })
            .collect();
        let (states, asked) = states_from(&checks, |path| {
            let named: BTreeMap<String, &str> = path
                .split("&check=")
                .skip(1)
                .map(|name| {
                    let name = name
                        .replace("%3A", ":")
                        .replace("%2F", "/")
                        .replace("%40", "@");
                    (name, "off")
                })
                .collect();
            serde_json::json!({ "states": named }).to_string()
        });
        let states = states.unwrap();
        assert!(states.keys().eq(&checks));
        assert!(states.values().all(|state| *state == CheckState::Off));
        assert!(asked.len() > 1);
        assert!(asked.iter().all(|path| path.len() <= STATES_QUERY_BYTES));
    }

    #[test]
    fn a_hub_that_answers_with_the_familys_record_gives_no_states() {
        let checks = BTreeSet::from(["replay:a".parse().unwrap()]);
        let (states, asked) = states_from(&checks, |_| {
            r#"{"family":"replay","family_rate":0.0,"checks":[]}"#.to_owned()
        });
        assert!(states.is_err());
        assert_eq!(
            asked,
            ["/checks/stats?family=replay&limit=1&check=replay%3Aa"]
        );
    }

    #[test]
    fn a_record_that_takes_over_ten_seconds_to_read_is_logged_with_its_family() {
        assert_eq!(slow_read("replay", "the hub", 10.0, 30_000), None);
        assert_eq!(
            slow_read("replay", "the hub", 1140.0, 30_000).unwrap(),
            "ignite: the record of replay took 1140 s to read from the hub (30000 checks)"
        );
    }
}
