//! Collecting the result of a supervised command.

use std::fs::{self, File};

use ignite_core::protocol::Usage;
use ignite_core::traits::RunResult;

use super::{COLLECTED, LOCK, RESULT, RESULT_NOT_WRITTEN, ResultFile, Run, SUPERVISOR_LOG};

impl Run {
    /// Blocks until the run's supervisor has exited, then returns the result it wrote and marks
    /// the run collected. A supervisor that died without writing one gives a result with no
    /// exit code, whose output names the supervisor's own log; its command, which nobody
    /// supervises any more, is killed with everything it started.
    pub fn wait(&self) -> RunResult {
        match &self.recovered {
            Some(result) => result.get_or_init(|| self.collect()).clone(),
            None => self.collect(),
        }
    }

    fn collect(&self) -> RunResult {
        if let Ok(lock) = File::open(self.dir.join(LOCK)) {
            let _ = lock.lock_shared();
        }
        let result = fs::read(self.dir.join(RESULT))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<ResultFile>(&bytes).ok());
        let _ = File::create(self.dir.join(COLLECTED));
        if let Some(file) = result {
            return RunResult {
                exit: file.exit,
                output: file.output,
                usage: file.usage,
                hung: file.hung,
            };
        }
        let log = fs::read_to_string(self.dir.join(SUPERVISOR_LOG)).unwrap_or_default();
        if log.contains(RESULT_NOT_WRITTEN) {
            // The supervisor was alive and the command had finished, but the result could not
            // be written. The command's own output is the best answer there is.
            eprintln!(
                "ignite: the supervisor of {} could not record its result; the exit code is lost",
                self.dir.display()
            );
            return RunResult {
                exit: None,
                output: self.output_path(),
                usage: Usage::default(),
                hung: false,
            };
        }
        // The supervisor died without a result, so nothing supervises its command any more.
        eprintln!(
            "ignite: the supervisor of {} ended without a result; ending its command",
            self.dir.display()
        );
        let _ = self.kill();
        RunResult {
            exit: None,
            output: self.dir.join(SUPERVISOR_LOG),
            usage: Usage::default(),
            hung: false,
        }
    }
}
