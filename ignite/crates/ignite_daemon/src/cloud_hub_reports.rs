//! A cloud worker's progress and terminal reports. A failed write must not end the
//! worker's only chance to give its ticket back.

use std::time::Duration;

use ignite_core::cli::cloud::STALL_S;
use ignite_core::protocol::cloud::{CloudGateFailure, CloudProgress, CloudRelease};
use ignite_core::time::SystemClock;
use ignite_core::traits::{Clock, Error, Result};

use super::{
    BASELINE_PATH, BaselineFailure, BaselineResolution, CloudHub, Sent, executable_commit,
};
use crate::claim::ReleaseRequest;

// With the normal half-second linear backoff, 120 pauses span about an hour.
// Bound the attempts too, even if the clock moves back.
const RELEASE_TRIES: u32 = 121;

impl CloudHub {
    /// A filing can create a request or a repair. A poll only reads the answer, so the
    /// landing's next poll can retry it if the hub is busy or the answer is lost.
    pub(super) fn baseline(&self, report: &BaselineFailure) -> Result<BaselineResolution> {
        if report.waiting.is_none() {
            return self.post(BASELINE_PATH, report);
        }
        let body = serde_json::to_vec(report).map_err(|error| Error::Invalid(error.to_string()))?;
        self.send_with_timeout(
            &self.agent,
            &self.session.tokens.work_token,
            "POST",
            BASELINE_PATH,
            Some(("application/json", &body)),
            Some(Duration::from_secs(5)),
        )
        .decode("POST", BASELINE_PATH)
    }

    /// A running verb sends a fresh heartbeat every five minutes. Retry a failed write
    /// promptly so that a short verb can report even if it ends before the next heartbeat.
    pub fn report_progress(&self, verb: &str) -> Result<()> {
        let progress = CloudProgress {
            executable_commit: executable_commit(),
            verb: verb.to_owned(),
        };
        self.report_work("/progress", &progress, 3)
    }

    /// A session that failed before leasing a tree may have no more commands to run.
    /// Keep retrying through a transient outage for the hour the launcher allows
    /// a silent worker. The first committed release revokes the
    /// work token, so a lost reply cannot cause a second release.
    pub(super) fn release_ticket(&self, release: &ReleaseRequest) -> Result<()> {
        let report = CloudRelease {
            reason: release.note.clone(),
            needs: release.needs.clone(),
            files: release.saved.files.clone(),
            cause: release.cause,
            hold: release.hold.clone(),
            restoration_refused: release.restoration_refused,
            incompatible: release.incompatible.clone(),
        };
        self.report_work("/release", &report, RELEASE_TRIES)
    }

    /// These two routes have no upload quota. Even a storage failure can clear, while
    /// a refusal of the session's token ends the retries immediately.
    fn report_work(&self, path: &str, report: &impl serde::Serialize, tries: u32) -> Result<()> {
        let body = serde_json::to_vec(report).map_err(|error| Error::Invalid(error.to_string()))?;
        let deadline = SystemClock.now().plus_seconds(2.0 * STALL_S);
        let sent = self.send_retrying_with(
            &self.short_agent,
            "POST",
            path,
            Some(("application/json", &body)),
            tries,
            |sent| {
                SystemClock.now() < deadline
                    && match sent {
                        Sent::Lost(_) => true,
                        Sent::Answered { status, .. } => *status >= 500,
                    }
            },
        );
        let _: serde::de::IgnoredAny = sent.decode("POST", path)?;
        Ok(())
    }

    /// Reports a gate's exit even if the session's work token has already been revoked.
    pub fn report_gate_failure(&self, report: &CloudGateFailure) -> Result<()> {
        let agent = crate::cloud::agent(&self.session.listener, Some(Duration::from_secs(5)));
        let path = "/gate-failure";
        let body = serde_json::to_vec(report).map_err(|error| Error::Invalid(error.to_string()))?;
        let mut attempt = 1;
        loop {
            let sent = self.send_with(
                &agent,
                &self.session.tokens.report_token,
                "POST",
                path,
                Some(("application/json", &body)),
            );
            let retry = match &sent {
                Sent::Lost(_) => true,
                Sent::Answered { status, .. } => *status >= 500 && *status != 507,
            };
            if !retry || attempt == 3 {
                let _: serde::de::IgnoredAny = sent.decode("POST", path)?;
                return Ok(());
            }
            std::thread::sleep(self.retry_pause * attempt);
            attempt += 1;
        }
    }
}

impl crate::cloud_progress::ProgressSink for CloudHub {
    fn progress(&self, verb: &str) -> Result<()> {
        self.report_progress(verb)
    }
}
