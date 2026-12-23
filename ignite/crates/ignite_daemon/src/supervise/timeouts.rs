//! Ends an agent's test run once several of its tests have reached the test runner's time limit.
//!
//! cargo-nextest ends a test at its limit and goes on to the next. When one cause makes many
//! tests too slow, each costs the whole limit, and the run is silent about it until its end. On
//! 2026-12-22 up to 40 tests at a time each regenerated every card, which took longer than the
//! 180 s limit on a cloud container's 2 test threads. Such a run took 48 to 65 minutes, and
//! Ignite then ran the failed tests once more, for as long again. Every timeout is output, so the
//! limit on silence never ended these runs.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// How many tests may reach their time limit before the run ends, in the command spec's
/// environment. It is unset for a run that needs a verdict on every test, such as a landing's.
pub(crate) const STOP_AFTER_TIMEOUTS: &str = "IGNITE_STOP_AFTER_TIMEOUTS";

/// The start of the line that names the timed-out tests, in the log of a run ended for them.
const STOPPED: &str = "ignite: stopped: ";

/// The tests that a growing log says reached their time limit.
pub(super) struct Timeouts {
    log: File,
    /// The log's last line so far, whose end is not written yet.
    partial: Vec<u8>,
    names: BTreeSet<String>,
    limit: usize,
}

impl Timeouts {
    /// Follows the log at `path` when `env` sets a limit.
    pub(super) fn follow(path: &Path, env: &[(String, String)]) -> Option<Self> {
        let (_, limit) = env.iter().find(|(name, _)| name == STOP_AFTER_TIMEOUTS)?;
        Some(Self {
            log: File::open(path).ok()?,
            partial: Vec::new(),
            names: BTreeSet::new(),
            limit: limit.parse().ok()?,
        })
    }

    /// Reads what the log gained, and returns the line that says why the run ends once the
    /// limit is reached.
    pub(super) fn reached(&mut self) -> Option<String> {
        // What a failed read did not return is read at the next call.
        let _ = self.log.read_to_end(&mut self.partial);
        let complete = self.partial.iter().rposition(|&byte| byte == b'\n')? + 1;
        for line in self.partial[..complete].split(|&byte| byte == b'\n') {
            self.names.extend(timed_out(line));
        }
        self.partial.drain(..complete);
        (self.names.len() >= self.limit).then(|| {
            let names: Vec<&str> = self.names.iter().map(String::as_str).collect();
            format!(
                "{STOPPED}{} tests reached the test runner's time limit, so the rest of the run \
                 was not waited for: {}. Find what makes them slow, or name only other tests",
                names.len(),
                names.join(", ")
            )
        })
    }
}

/// The test that `line` of cargo-nextest's libtest JSON says reached its time limit. The JSON
/// escapes a test's own output, so a test cannot print such a line.
fn timed_out(line: &[u8]) -> Option<String> {
    if !line.starts_with(b"{") {
        return None;
    }
    let event: serde_json::Value = serde_json::from_slice(line).ok()?;
    (event["type"] == "test" && event["reason"] == "time limit exceeded")
        .then(|| event["name"].as_str().map(str::to_owned))?
}

/// Why the run with the log at `path` was ended early, if timed-out tests ended it.
pub(crate) fn stopped_by_timeouts(path: &Path) -> Option<String> {
    let text = String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned();
    text.lines()
        .find_map(|line| line.strip_prefix(STOPPED))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;

    fn event(test: &str, reason: &str) -> String {
        format!(
            "{{\"type\":\"test\",\"event\":\"failed\",\"name\":\"a::a${test}\",\
             \"reason\":\"{reason}\"}}\n"
        )
    }

    #[test]
    fn a_run_stops_at_the_limit_and_names_each_timed_out_test_once() {
        let path = ignite_core::test_files::temp_dir()
            .join(format!("ignite-timeouts-{}", std::process::id()));
        let mut log = File::create(&path).unwrap();
        assert!(Timeouts::follow(&path, &[]).is_none());
        let env = [(STOP_AFTER_TIMEOUTS.to_owned(), "2".to_owned())];
        let mut timeouts = Timeouts::follow(&path, &env).unwrap();
        assert_eq!(timeouts.reached(), None);

        let slow = event("slow", "time limit exceeded");
        log.write_all(slow.as_bytes()).unwrap();
        log.write_all(slow.as_bytes()).unwrap();
        log.write_all(event("wrong", "assertion").as_bytes())
            .unwrap();
        assert_eq!(timeouts.reached(), None);

        // A line counts once it is whole.
        let slower = event("slower", "time limit exceeded");
        let (start, end) = slower.split_at(40);
        log.write_all(start.as_bytes()).unwrap();
        assert_eq!(timeouts.reached(), None);
        log.write_all(end.as_bytes()).unwrap();
        let why = timeouts.reached().unwrap();
        assert!(why.contains("2 tests"), "{why}");
        assert!(why.contains("a::a$slow, a::a$slower."), "{why}");

        assert_eq!(stopped_by_timeouts(&path), None);
        writeln!(log, "{why}").unwrap();
        assert_eq!(
            stopped_by_timeouts(&path).as_deref(),
            why.strip_prefix(STOPPED)
        );
        let _ = std::fs::remove_file(&path);
    }
}
