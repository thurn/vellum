//! Run the express commands in the caller's own build tree.

use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

use ignite_core::protocol::host::ExpressBuildStage;
use ignite_os::proc::Processes as _;

use super::formatting::Reuse;
use super::{ExpressRun, HANG_LIMIT, LOOK_EVERY, MachineExpress, Release, steps, tail};

impl MachineExpress {
    /// Runs checks in order, skipping build commands and formatting checks with a matching
    /// pass. Stops at the first failure.
    ///
    /// The build outputs are prepared once, before the first command that builds, and recorded
    /// once, after the last. The commands run back to back on the same files and write into the
    /// same directory, so preparing again between them would repeat the wait for a build slot,
    /// the cleanup and the disk check. The log both write is measured whole.
    pub(super) fn run_commands(
        &self,
        tree: &Path,
        dir: &str,
        commands: &[String],
        non_build_commands: &[String],
        reuse: &Reuse<'_>,
        run: &mut ExpressRun,
    ) {
        // A seed swaps the target directory in once no build holds Cargo's lock, which
        // cargo-nextest gives up while the tests run (see `trees::wait_for_seed_on_disk`).
        if let Err(why) = crate::trees::wait_for_seed_on_disk(tree, HANG_LIMIT) {
            run.failure = Some(("waiting for the tree's seed".to_owned(), why));
            return;
        }
        let target = Path::new(dir).join("target");
        let dir = tree.join(dir);
        let build_log = tree.join(&target).join("express.log");
        // Creating target for a formatting check would occupy a build slot before admission.
        let check_log = tree.with_added_extension("express-check.log");
        let mut first_build = true;
        let mut first_check = true;
        // The recorder of the prepared outputs, and how the last build command ended.
        let mut prepared = None;
        let mut stage = ExpressBuildStage::Passed;
        for command in commands {
            let builds_outputs = !non_build_commands.contains(command);
            if builds_outputs && reuse.builds {
                run.reused_builds += 1;
                continue;
            }
            if reuse
                .formatting
                .is_some_and(|checks| checks.passed_before(command))
            {
                run.reused_formatting += 1;
                continue;
            }
            let _step = steps::during(format!("setting up or recording `{command}`"));
            let builds = self.builds.as_ref().filter(|_| builds_outputs);
            if let Some(builds) = builds
                && prepared.is_none()
                && let Err(error) = builds.express_build(tree, &target, ExpressBuildStage::Prepare)
            {
                run.failure = Some((
                    "preparing express build outputs".to_owned(),
                    error.to_string(),
                ));
                return;
            }
            prepared = prepared.or(builds);
            let (log, first) = if builds_outputs {
                (&build_log, &mut first_build)
            } else {
                (&check_log, &mut first_check)
            };
            let result = self.run_prepared(tree, &dir, command, run, log, *first);
            *first = false;
            if builds.is_some() && result.is_err() {
                stage = ExpressBuildStage::Failed;
            }
            if let Err(why) = result {
                run.failure = Some((command.clone(), why));
                break;
            }
            if let Some(checks) = reuse.formatting {
                checks.passed(command);
            }
        }
        if let Some(builds) = prepared
            && let Err(error) = builds.express_build(tree, &target, stage)
        {
            eprintln!("ignite: cannot record express build outputs: {error}");
        }
    }

    fn run_prepared(
        &self,
        tree: &Path,
        dir: &Path,
        command: &str,
        run: &mut ExpressRun,
        log: &Path,
        first: bool,
    ) -> Result<(), String> {
        let products = crate::build::product_lock(tree).map_err(|error| error.to_string())?;
        products.lock().map_err(|error| error.to_string())?;
        let tree_lock = crate::trees::command_lock(tree).map_err(|error| error.to_string())?;
        tree_lock.lock_shared().map_err(|error| error.to_string())?;
        if let Some(parent) = log.parent() {
            fs::create_dir_all(parent)
        } else {
            Ok(())
        }
        .and_then(|()| {
            if first {
                File::create(log).map(|_| ())
            } else {
                Ok(())
            }
        })
        .map_err(|error| format!("cannot write {}: {error}", log.display()))?;
        let borrowed = self.borrow();
        let cores = self.cores + borrowed.as_ref().map_or(0, |loan| loan.cores);
        run.cores = cores;
        let _release = borrowed.map(|loan| Release {
            lender: self.lender.clone().expect("a loan came from a lender"),
            loan,
        });
        let _command = steps::uncovered::express_command(command, cores);
        let began = Instant::now();
        let result = Self::run_one(command, dir, log, cores);
        run.ran
            .push((command.to_owned(), began.elapsed().as_secs_f64()));
        result
    }

    /// Runs one command in `dir`, its output appended to `log`; `Err` holds why it failed.
    fn run_one(command: &str, dir: &Path, log: &Path, cores: u32) -> Result<(), String> {
        let mut words = command.split_whitespace();
        let program = words.next().ok_or("an empty command")?;
        let mut out = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(|e| format!("cannot open {}: {e}", log.display()))?;
        let start = out.metadata().map_or(0, |m| m.len());
        let _ = writeln!(out, "$ {command}");
        let err = out.try_clone().map_err(|e| e.to_string())?;
        // Read back through this handle, not the path: a log moved away meanwhile, as a seed
        // once swapped a whole target directory, still holds what the command wrote.
        let written = File::open(log).map_err(|e| format!("cannot open {}: {e}", log.display()))?;
        let count = cores.to_string();
        let mut process = Command::new(program);
        process
            .args(words)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err)
            // The tree's own target directory is the one kept warm, whatever the daemon's
            // environment says, and no jobserver of the daemon's is inherited.
            .env("CARGO_LOG", crate::cargo_layout::FINGERPRINT_LOG)
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("CARGO_MAKEFLAGS")
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS");
        for name in [
            "CARGO_BUILD_JOBS",
            "RUST_TEST_THREADS",
            "NEXTEST_TEST_THREADS",
            "IGNITE_CORES",
        ] {
            process.env(name, &count);
        }
        let native = ignite_os::Native;
        let mut group = native
            .spawn_group(&mut process)
            .map_err(|e| format!("cannot start `{command}`: {e}"))?;
        // Observe the existing nextest process rather than paying for a separate
        // Cargo invocation. The failure tail seeks back to the same start offset.
        let mut reader = BufReader::new(&written);
        let mut compiling =
            steps::uncovered::nextest_run(command) && reader.seek(SeekFrom::Start(start)).is_ok();
        let mut line = Vec::new();
        let began = Instant::now();
        let status = loop {
            match group.child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {}
                Err(error) => return Err(format!("cannot wait for `{command}`: {error}")),
            }
            if compiling && tests_started(&mut reader, &mut line) {
                steps::uncovered::nextest_started(command, cores);
                compiling = false;
            }
            let why = if steps::stop_requested() {
                Some("the run was stopped".to_owned())
            } else if began.elapsed() > HANG_LIMIT {
                Some(format!("it ran past {} s", HANG_LIMIT.as_secs()))
            } else {
                None
            };
            if let Some(why) = why {
                let _ = native.end_group(&mut group);
                let _ = group.child.wait();
                return Err(why);
            }
            std::thread::sleep(LOOK_EVERY);
        };
        if status.success() {
            Ok(())
        } else {
            Err(tail(written, start))
        }
    }
}

/// Nextest prints its run ID after compiling and listing tests, even with
/// `--cargo-quiet`. A poll can end partway through a line. An unreadable log
/// affects only the timing breakdown, never the command's result.
fn tests_started(reader: &mut impl BufRead, line: &mut Vec<u8>) -> bool {
    // Bound the work before checking for cancellation, even if a noisy compiler
    // writes continuously or leaves a long diagnostic without a newline.
    let mut reader = reader.take(1024 * 1024);
    while let Ok(n) = reader.read_until(b'\n', line) {
        if n == 0 || !line.ends_with(b"\n") {
            line.truncate(256);
            break;
        }
        if line.trim_ascii_start().starts_with(b"Nextest run ID ") {
            return true;
        }
        line.clear();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nextest_banner_can_cross_two_polls() {
        let mut line = Vec::new();
        assert!(!tests_started(
            &mut &b"compiler output\n Nextest ru"[..],
            &mut line
        ));
        assert!(tests_started(
            &mut &b"n ID abc with nextest profile: express\n"[..],
            &mut line
        ));
    }
}
