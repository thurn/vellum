//! The two adapters that turn a family's commands into checks and outcomes (see "Reporting
//! results" in `docs/ignite.md`).
//!
//! - `jsonl`: the family's `list` command prints one JSON line per check,
//!   `{"check": "<family>:<name>", "inputs": [...], "digest": "..."}`, where `inputs` are path
//!   patterns the check reads beyond the family's own and the optional `digest` stands for what
//!   it reads that no file holds (see [`Listed::digest`]). Its `run` command, with `{checks}`
//!   replaced by the names, writes one JSON line per check to the file named by
//!   `IGNITE_RESULTS`: `{"check", "outcome", "at", "message", "reason", "partial",
//!   "unkeyed"}`. An
//!   `incomplete` line may give the `reason` `cannot-run` when a tool, a virtual machine or a
//!   download this machine lacks stops the check. If the adapter cannot build a check's own
//!   binary, it writes `{"check":"unit:a","outcome":"incomplete","reason":"build-failed"}`
//!   for that check. Neither reason triggers an immediate retry. A failed build is tried again
//!   in the next tip round. A tool that judges a check in several steps marks each line but
//!   the last `"partial": true`. A final partial pass leaves the check `incomplete` because
//!   its later steps never reported. A line marked `"unkeyed": true` says that the check read
//!   something its input hash does not cover, so its result counts for this run and is never
//!   stored. [`UNKEYED_ENV`] tells the command that this daemon knows the mark.
//!   Both commands receive `IGNITE_MACHINE`, the daemon's registered machine ID. With
//!   `machine_relative = true`, every list line needs a nonempty digest of the measurement
//!   environment and calibration used by its run.
//! - `nextest`: cargo-nextest's own output. `cargo nextest list --message-format json` gives the
//!   tests of each test binary, and `cargo nextest run --message-format libtest-json-plus` one
//!   JSON line per test event. A test's check is named `<family>:<binary id>::<test>`, so a
//!   library's unit test reads `rust:<package>::<module path>::<test>`.
//!
//! Commands are split on whitespace and run without a shell, so a check name is always one
//! argument however it is spelled.

use std::borrow::Borrow;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    IncompleteReason, OUTPUT_TAIL_BYTES, OUTPUT_TAIL_LINES, ResultCost,
};

/// The variable that names the file a `jsonl` family's `run` command writes its results to.
pub const RESULTS_ENV: &str = "IGNITE_RESULTS";

/// The variable that tells a `jsonl` family's `run` command that its `list` was given
/// `IGNITE_GATE_PATHS`, so a check may read only the files its listed inputs name. A run
/// without it must read all that the whole listing names, or a pass of part of the tree would be
/// stored for the whole.
pub const NARROWED_ENV: &str = "IGNITE_NARROWED";

/// The variable that tells a `jsonl` family's `run` command that a result marked
/// `"unkeyed": true` is not stored. A daemon that does not set it ignores the mark and would
/// store the result, so a command must then report such a check another way.
pub const UNKEYED_ENV: (&str, &str) = ("IGNITE_UNKEYED_RESULTS", "1");

/// The variable that names the family of each `list` and `run` command, so that a tip round
/// can add what each family's check commands spent (see `ignite_core::family_budget`).
pub const FAMILY_ENV: &str = "IGNITE_FAMILY";

/// The placeholder in a `jsonl` family's `run` command for the names of the checks to run.
const CHECKS: &str = "{checks}";

/// The variable cargo-nextest needs before it writes libtest JSON.
pub const NEXTEST_JSON_ENV: (&str, &str) = ("NEXTEST_EXPERIMENTAL_LIBTEST_JSON", "1");

/// cargo-nextest's list command, when the family names none.
const NEXTEST_LIST: &str =
    "cargo nextest list --cargo-message-format json-render-diagnostics --message-format json";

/// cargo-nextest's run command, when the family names none.
const NEXTEST_RUN: &str = "cargo nextest run --no-fail-fast --message-format libtest-json-plus";

/// One check a family's `list` command printed. It is stored as JSON with the family's listing
/// (see `checks::listings`), so the fields that are usually empty are left out there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub check: CheckName,
    /// A stage-specific adapter may include more than one variant of a witness.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub candidate_required: bool,
    /// The check is in the sample that runs in the gate of a change to one of its family's
    /// `rule_inputs`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rule_sample: bool,
    /// Stable identity across a test rename, independent of result reuse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Path patterns the check reads beyond its family's `inputs`. Equal lists share one text.
    #[serde(default, skip_serializing_if = "<[String]>::is_empty")]
    pub inputs: Arc<[String]>,
    /// What the check reads that no file in the tree holds, as the family's `list` command
    /// summarizes it, such as the commit subjects since the branch left staging. It enters the
    /// input hash, so a pass is reused only while it is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// The workspace package that holds the check, which `crate-closure` starts from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// How cargo-nextest names the test, for a `nextest` family.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// Why the listing is incomplete, on the one entry named `<family>:listing` that stands
    /// for the checks a listing named but Ignite refused (see [`jsonl_list`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

/// A test as cargo-nextest names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// Such as `game_rules` for a library or `game_cli::cli` for an integration test.
    pub binary_id: String,
    /// The part before `$` in a libtest event's name: `<package>::<binary name>`.
    pub libtest: String,
    /// The test's path inside its binary, such as `tests::entering::aura`.
    pub test: String,
}

/// What a run said about one check.
#[allow(clippy::struct_excessive_bools)] // each mirrors a field an adapter reports
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reported {
    pub harness: bool,
    pub check: CheckName,
    pub outcome: Outcome,
    /// The file and line of a failure, such as `src/a.rs:88`.
    pub at: Option<String>,
    /// The first lines of a failure's message.
    pub message: Option<String>,
    /// An excerpt from this test's captured output, for a flaky report.
    pub diagnostic: Option<String>,
    /// Why an `incomplete` check has no verdict, if the command said.
    pub reason: Option<IncompleteReason>,
    /// A failure the command blamed on a signal from outside the check, such as the SIGTERM
    /// that cancels a whole cargo-nextest run, rather than on the check itself.
    pub interrupted: bool,
    /// The check read something its input hash does not cover, so its result is not stored.
    pub unkeyed: bool,
    /// The command stored the measurement that failed, so running it again would only print
    /// the same result. The failure needs no second run.
    pub recorded: bool,
    /// What this check's own test process cost, when the run recorded it. `None` makes the
    /// caller charge the check an equal share of the command's usage.
    pub cost: Option<ResultCost>,
}

impl Reported {
    pub(super) fn build_failed(&self) -> bool {
        self.outcome == Outcome::Incomplete && self.reason == Some(IncompleteReason::BuildFailed)
    }
}

/// A command as arguments: split on whitespace.
pub fn words(command: &str) -> Vec<String> {
    command.split_whitespace().map(str::to_owned).collect()
}

/// A `jsonl` family's `run` command for `checks`: each name is its own argument where the
/// command says `{checks}`, or after the command if it does not.
pub fn jsonl_run(run: &str, checks: &[&CheckName]) -> Vec<String> {
    let names = checks.iter().map(|c| c.as_str().to_owned());
    let mut args = Vec::new();
    let mut placed = false;
    for word in words(run) {
        if word == CHECKS {
            args.extend(names.clone());
            placed = true;
        } else {
            args.push(word);
        }
    }
    if !placed {
        args.extend(names);
    }
    args
}

/// The checks in a `jsonl` family's listing. Lines that are not a check of `family` are ignored,
/// so a tool may print progress beside them.
///
/// A line that names a check of `family` that Ignite refuses (a name with whitespace in it, or
/// a line that is not otherwise a check) would lose that check without a word, so the listing
/// ends with one more entry, `<family>:listing`, whose [`Listed::refused`] names those lines.
/// The runner counts that entry as an incomplete check.
pub fn jsonl_list(text: &str, family: &str) -> Vec<Listed> {
    #[derive(Deserialize)]
    struct Line {
        check: CheckName,
        #[serde(default)]
        candidate_required: bool,
        #[serde(default)]
        rule_sample: bool,
        #[serde(default)]
        location: Option<String>,
        #[serde(default)]
        inputs: Vec<String>,
        digest: Option<String>,
        /// The workspace package the check belongs to, for a family whose products build per
        /// package (`crate-closure` in a product's inputs, `{packages}` in its build).
        #[serde(default)]
        package: Option<String>,
    }
    let mut listed = Vec::new();
    let mut lists = super::listings::InputLists::default();
    let mut refused = Vec::new();
    for text in text.lines().map(str::trim) {
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            continue;
        };
        let Some(name) = value.get("check").and_then(Value::as_str) else {
            continue;
        };
        if name.split_once(':').map(|(f, _)| f) != Some(family) {
            continue;
        }
        match serde_json::from_value::<Line>(value.clone()) {
            Ok(line) => listed.push(Listed {
                check: line.check,
                location: line.location,
                candidate_required: line.candidate_required,
                rule_sample: line.rule_sample,
                inputs: lists.share(line.inputs.into()),
                digest: line.digest,
                package: line.package,
                target: None,
                refused: None,
            }),
            Err(error) => refused.push(format!("{name:?} ({error})")),
        }
    }
    if !refused.is_empty()
        && let Ok(check) = CheckName::new(format!("{family}:listing"))
    {
        listed.push(Listed {
            location: None,
            candidate_required: false,
            rule_sample: false,
            check,
            inputs: Arc::default(),
            digest: None,
            package: None,
            target: None,
            refused: Some(refused_message(family, &refused)),
        });
    }
    listed
}

/// How many refused names [`refused_message`] quotes; the rest are only counted, so that one
/// family with many bad names does not write a log line of tens of kilobytes.
const REFUSED_QUOTED: usize = 3;

/// The message of a family's `<family>:listing` check: how many listed names Ignite refused,
/// and the first few of them with the reason.
fn refused_message(family: &str, refused: &[String]) -> String {
    let quoted = refused[..refused.len().min(REFUSED_QUOTED)].join(", ");
    let more = refused.len().saturating_sub(REFUSED_QUOTED);
    let rest = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    format!(
        "the listing of {family} named {} check(s) Ignite refuses, which never run: {quoted}{rest}",
        refused.len()
    )
}

/// The results a `jsonl` family's `run` command wrote. A later line for a check replaces an
/// earlier one, except that nothing replaces a failure: a tool that judges one check in several
/// steps, such as a page in each layout, may write a line per step, and a pass from the last
/// step must not hide a failure from an earlier one. A pass marked `partial` is not a verdict:
/// a check whose last line is one is `incomplete` with no reason, which the runner retries.
/// A check is `unkeyed` if any of its lines is.
pub fn jsonl_results(text: &str) -> Vec<Reported> {
    parsed_results(text).0
}

/// A reported build failure can explain a nonzero exit even when a sibling passed last.
pub(super) fn jsonl_command_results(
    text: &str,
    run: &ignite_core::traits::RunResult,
) -> Vec<Reported> {
    let reported = jsonl_results(text);
    append_failures(&run.output, &reported);
    let explained = reported
        .iter()
        .any(|r| r.outcome == Outcome::Fail || (run.exit.is_some() && r.build_failed()));
    // A failure cannot explain a supervisor stop. The last passing line
    // might still have more steps to come.
    if run.hung || (run.exit != Some(0) && (!explained || super::execute::interrupted(run))) {
        return jsonl_results_cut_short(text);
    }
    reported
}

/// The results of a `jsonl` run that was cut short: it hung, or ended by a signal or by an
/// error that no failing check explains. A check whose last line is a `partial` pass is already
/// `incomplete` (see [`jsonl_results`]). A tool that does not mark its steps may still have been
/// in the middle of the check of the last line written, and its pass says nothing about the
/// steps that never ran, so that line also becomes `incomplete` with no reason, which the
/// runner retries on its own.
pub fn jsonl_results_cut_short(text: &str) -> Vec<Reported> {
    let (mut reported, last) = parsed_results(text);
    for r in &mut reported {
        if Some(&r.check) == last.as_ref() && r.outcome == Outcome::Pass {
            r.outcome = Outcome::Incomplete;
            r.reason = None;
            r.message = Some("the command ended after this check's last passing step".to_owned());
        }
    }
    reported
}

/// Appends the place and message of each failure in `reported` to `output`, the file that
/// holds a `jsonl` run's whole output. The tool writes them only to its results file, which the
/// runner reads and deletes, so the saved output that a failure and its regression ticket point
/// to said nothing about why the check failed.
pub fn append_failures(output: &std::path::Path, reported: &[Reported]) {
    use std::fmt::Write as _;
    use std::io::Write as _;
    let mut text = String::new();
    for r in reported {
        if r.build_failed() {
            let _ = write!(text, "\n{} could not be built", r.check);
        } else if r.outcome == Outcome::Fail {
            let _ = write!(text, "\n{} failed", r.check);
        } else {
            continue;
        }
        if let Some(at) = &r.at {
            let _ = write!(text, " at {at}");
        }
        if let Some(message) = &r.message {
            let _ = write!(text, ":\n{message}");
        }
        text.push('\n');
    }
    if text.is_empty() {
        return;
    }
    let appended = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(output)
        .and_then(|mut file| file.write_all(text.as_bytes()));
    if let Err(error) = appended {
        eprintln!(
            "ignite: the failures were not added to {}: {error}",
            output.display()
        );
    }
}

/// The results in `text` (see [`jsonl_results`]) and the check the last line names.
fn parsed_results(text: &str) -> (Vec<Reported>, Option<CheckName>) {
    #[derive(Deserialize)]
    struct Line {
        check: CheckName,
        outcome: Outcome,
        #[serde(default)]
        advisory: serde_json::Value,
        at: Option<String>,
        message: Option<String>,
        #[serde(default)]
        reason: Option<IncompleteReason>,
        /// More steps of this check follow.
        #[serde(default)]
        partial: bool,
        #[serde(default)]
        unkeyed: bool,
        #[serde(default)]
        recorded: bool,
    }
    let mut reported: Vec<Reported> = Vec::new();
    let mut last = None;
    for line in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Line>(l.trim()).ok())
    {
        last = Some(line.check.clone());
        let harness = line.outcome == Outcome::Fail
            && line.advisory.as_str() == Some("harness")
            && !line.partial
            && line
                .message
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
        if let Some(prior) = reported
            .iter_mut()
            .find(|r| r.check == line.check && r.outcome == Outcome::Fail)
        {
            if line.outcome != Outcome::Pass {
                prior.harness &= harness;
            }
            prior.unkeyed |= line.unkeyed;
            continue;
        }
        // What one step read counts for the whole check.
        let unkeyed = line.unkeyed || reported.iter().any(|r| r.check == line.check && r.unkeyed);
        reported.retain(|r| r.check != line.check);
        let unfinished = line.partial && line.outcome == Outcome::Pass;
        reported.push(Reported {
            harness,
            check: line.check,
            outcome: if unfinished {
                Outcome::Incomplete
            } else {
                line.outcome
            },
            at: line.at,
            message: if unfinished {
                Some("the command ended before this check's last step reported".to_owned())
            } else {
                line.message
            },
            diagnostic: None,
            reason: if unfinished { None } else { line.reason },
            interrupted: false,
            unkeyed,
            recorded: line.recorded && line.outcome == Outcome::Fail,
            cost: None,
        });
    }
    (reported, last)
}

/// A `nextest` family's list command, with `{packages}` standing for Cargo's arguments that
/// select `packages`, or the whole workspace less `exclude` when none are named, as in a
/// product's build (see `crate::build`).
pub fn nextest_list_command(
    list: Option<&str>,
    packages: &[String],
    exclude: &[String],
) -> Vec<String> {
    crate::build::command(list.unwrap_or(NEXTEST_LIST), packages, exclude)
}

/// A `nextest` family's run command for `targets`, selected with a filterset, with
/// `{packages}` replaced as in [`nextest_list_command`]. cargo-nextest compiles every test
/// binary of the packages a run selects before it runs any test, so a run of one package's
/// tests that selected the whole workspace compiled every package's.
pub fn nextest_run_command(
    run: Option<&str>,
    packages: &[String],
    exclude: &[String],
    targets: &[&Target],
) -> Vec<String> {
    let mut args = crate::build::command(run.unwrap_or(NEXTEST_RUN), packages, exclude);
    let filter: Vec<String> = targets
        .iter()
        .map(|t| format!("(binary_id(={}) & test(={}))", t.binary_id, t.test))
        .collect();
    args.extend(super::split::filter_args(&filter));
    args
}

/// The runnable tests in cargo-nextest's JSON listing. An empty package selection can
/// produce a valid empty listing. Missing or malformed listing data returns `None`.
pub fn nextest_list(text: &str, family: &str) -> Option<Vec<Listed>> {
    let listing = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .find(|value| value.get("rust-suites").is_some())?;
    let mut listed = Vec::new();
    for suite in listing["rust-suites"].as_object()?.values() {
        let binary_id = suite["binary-id"].as_str()?;
        let package = suite["package-name"].as_str()?;
        let libtest = format!("{package}::{}", suite["binary-name"].as_str()?);
        for (test, case) in suite["testcases"].as_object()? {
            let matches = case["filter-match"]["status"].as_str()? == "matches";
            if !matches || case["ignored"].as_bool()? {
                continue;
            }
            let check = CheckName::new(format!("{family}:{binary_id}::{test}")).ok()?;
            listed.push(Listed {
                location: None,
                candidate_required: false,
                rule_sample: false,
                check,
                inputs: Arc::default(),
                digest: None,
                package: Some(package.to_owned()),
                target: Some(Target {
                    binary_id: binary_id.to_owned(),
                    libtest: libtest.clone(),
                    test: test.clone(),
                }),
                refused: None,
            });
        }
    }
    Some(listed)
}

/// The outcomes in cargo-nextest's libtest JSON for the tests in `listed`. A test that started
/// and never finished is not reported. A failed test that nextest's own status lines say a
/// signal from outside ended is marked `interrupted` (see [`killed_from_outside`]).
pub fn nextest_results<L: Borrow<Listed>>(text: &str, listed: &[L]) -> Vec<Reported> {
    let mut reported = Vec::new();
    let killed = killed_from_outside(text);
    for event in text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
    {
        if event["type"] != "test" {
            continue;
        }
        let outcome = match event["event"].as_str() {
            Some("ok") => Outcome::Pass,
            Some("failed") => Outcome::Fail,
            _ => continue,
        };
        let Some((libtest, test_name)) = event["name"].as_str().and_then(|n| n.split_once('$'))
        else {
            continue;
        };
        let Some(found) = listed.iter().map(Borrow::borrow).find(|l: &&Listed| {
            l.target
                .as_ref()
                .is_some_and(|t| t.libtest == libtest && t.test == test_name)
        }) else {
            continue;
        };
        let stdout = event["stdout"].as_str().unwrap_or_default();
        let (at, message, diagnostic) = if outcome == Outcome::Fail {
            let (at, message) = panic_location(stdout);
            (at, message, nextest_diagnostic(stdout))
        } else {
            (None, None, None)
        };
        let interrupted = outcome == Outcome::Fail
            && found.target.as_ref().is_some_and(|t| {
                let name = format!(" {} {}", t.binary_id, t.test);
                killed.iter().any(|line| line.ends_with(&name))
            });
        reported.push(Reported {
            harness: false,
            check: found.check.clone(),
            outcome,
            at,
            message,
            diagnostic,
            reason: None,
            interrupted,
            unkeyed: false,
            recorded: false,
            cost: None,
        });
    }
    reported
}

/// The signals that come from outside a test: a cancelled run, a stopped verb or a killed
/// process group. A crash such as `SIGSEGV` or `SIGABRT` is the test's own failure.
const OUTSIDE_SIGNALS: [&str; 5] = ["SIGTERM", "SIGKILL", "SIGINT", "SIGHUP", "SIGQUIT"];

/// cargo-nextest's status lines for tests that a signal from outside ended, trimmed, such as
/// `SIGTERM [   0.036s] ( 890/1376) render::all frames::a_shake`. Each ends with the
/// test's binary ID and name. Its libtest JSON reports such a test as an ordinary failure.
fn killed_from_outside(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| {
            OUTSIDE_SIGNALS.iter().any(|signal| {
                line.strip_prefix(signal)
                    .is_some_and(|rest| rest.trim_start().starts_with('['))
            })
        })
        .collect()
}

const PANIC_MARKER: &str = " panicked at ";

/// Start at the panic when the test logged other output before it. Keep half the report's
/// line and byte budgets available for the command summary.
fn nextest_diagnostic(stdout: &str) -> Option<String> {
    let stdout = stdout.trim();
    if stdout.is_empty() {
        return None;
    }
    let start = stdout.find(PANIC_MARKER).map_or(0, |panic| {
        stdout[..panic].rfind('\n').map_or(0, |line| line + 1)
    });
    let excerpt = &stdout[start..];
    let end = excerpt.floor_char_boundary(OUTPUT_TAIL_BYTES / 2);
    Some(
        excerpt[..end]
            .lines()
            .take(OUTPUT_TAIL_LINES / 2)
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// The file and line of the first panic in a test's output, and the two lines after it.
fn panic_location(output: &str) -> (Option<String>, Option<String>) {
    let Some((_, rest)) = output.split_once(PANIC_MARKER) else {
        return (None, first_lines(output));
    };
    let (location, after) = rest.split_once('\n').unwrap_or((rest, ""));
    let location = location.trim_end_matches(':');
    // `src/a.rs:88:5` becomes `src/a.rs:88`.
    let at = match location.rsplit_once(':') {
        Some((file_line, column)) if column.chars().all(|c| c.is_ascii_digit()) => file_line,
        _ => location,
    };
    (Some(at.to_owned()), first_lines(after))
}

fn first_lines(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(2)
        .collect();
    (!lines.is_empty()).then(|| lines.join("  "))
}
#[cfg(test)]
#[path = "adapters_tests.rs"]
mod tests;
