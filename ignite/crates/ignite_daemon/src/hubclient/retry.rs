//! Retries requests while the hub is starting or unavailable.

use serde::{Serialize, de::DeserializeOwned};
use std::time::{Duration, Instant};

use ignite_core::traits::{Error, Result};

use super::{
    Answer, HubClient, MAX_BODY_BYTES, MAX_RETRY_PAUSE, REQUEST_TIMEOUT, TOO_LARGE, decode,
};

/// How long one listing request may take, its retries included.
const LISTING_DEADLINE: Duration = Duration::from_secs(300);

/// A pre-upgrade hub can take almost two minutes to join a large waiting list
/// to its repairs. Share one deadline between retries so a landing still
/// stops before the staging lease's initial three minutes have elapsed.
///
/// Check listings share a longer deadline, because their size and the link between two machines
/// decide how long they take. With 30 seconds a try, a machine that needed 42 to 76 seconds for
/// one part of a listing failed four times, then spent up to 33 minutes making the listing
/// itself. The connection and the start of the reply keep the ordinary limit (see
/// [`HubClient::post_raw`]), so a hub that is down is still noticed as soon as before.
fn timeout(path: &str, elapsed: Duration) -> std::result::Result<Duration, ureq::Error> {
    let shared = match path {
        "/tips/shared" | "/fleet" => Duration::from_secs(150),
        "/listings/lookup" | "/listings/store" => LISTING_DEADLINE,
        _ => return Ok(REQUEST_TIMEOUT),
    };
    shared
        .checked_sub(elapsed)
        .filter(|d| !d.is_zero())
        .ok_or(ureq::Error::Timeout(ureq::Timeout::Global))
}

/// Adds the time from its creation to its drop to Ignite's own-work tally (see
/// `ignite_core::own_work`).
struct Tallied(String, Instant);

impl Tallied {
    fn new(label: String) -> Self {
        Self(label, Instant::now())
    }
}

impl Drop for Tallied {
    fn drop(&mut self) {
        ignite_core::own_work::record(&self.0, self.1.elapsed().as_secs_f64());
    }
}

impl HubClient {
    pub(super) fn get_with_limit<R: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
        limit: Option<u64>,
    ) -> Result<R> {
        let url = format!("{}{path}", self.base);
        let started = Instant::now();
        let _tally = Tallied::new(format!("GET {path}"));
        let answer = self.with_retries(path, limit, || {
            let mut request = self.authorized(self.agent.get(&url));
            for (key, value) in query {
                request = request.query(*key, value);
            }
            request
                .config()
                .timeout_global(Some(timeout(path, started.elapsed())?))
                .build()
                .call()
        })?;
        decode(path, &self.ok(path, answer)?.body)
    }

    pub(super) fn post_raw<B: Serialize>(
        &self,
        path: &str,
        body: &B,
        success_body_limit: Option<u64>,
    ) -> Result<Answer> {
        let bytes = serde_json::to_vec(body).map_err(|e| Error::Invalid(e.to_string()))?;
        // The hub answers an oversized body with 413 and closes the connection before reading
        // it, so the client, still writing, sees a broken pipe instead of the 413. Checking the
        // size first gives the caller the verdict without sending the body.
        if bytes.len() as u64 > MAX_BODY_BYTES {
            return Err(Error::Invalid(format!(
                "{TOO_LARGE}{path}: the body is {} bytes, over the hub's limit of \
                 {MAX_BODY_BYTES}; it was not sent",
                bytes.len()
            )));
        }
        let url = format!("{}{path}", self.base);
        let started = Instant::now();
        let _tally = Tallied::new(format!("POST {path}"));
        self.with_retries(path, success_body_limit, || {
            let limit = timeout(path, started.elapsed())?;
            let mut config = self
                .authorized(self.agent.post(&url))
                .header("Content-Type", "application/json")
                .config()
                .timeout_global(Some(limit));
            if path.starts_with("/listings/") {
                config = config
                    .timeout_connect(Some(REQUEST_TIMEOUT))
                    .timeout_recv_response(Some(REQUEST_TIMEOUT));
            }
            config.build().send(&bytes[..])
        })
    }

    /// Sends a request, trying again while the hub cannot be reached or answers with a server
    /// error: `retries` times, and for as long as [`HubClient::restart_window`] while the hub
    /// looks like it is restarting ([`restarting_status`], [`restarting_error`]), counted from the
    /// first failure that looked like a restart. A 401 is sent
    /// again once, after the token is read again ([`HubClient::reading_token_from`]); `send`
    /// builds each request afresh, so the new token goes with it.
    pub(super) fn with_retries(
        &self,
        path: &str,
        success_body_limit: Option<u64>,
        send: impl Fn() -> std::result::Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Answer> {
        // The window starts at the first failure that looks like a restart, not at the first try.
        // A `/feed` long poll or a slow request could already have run past the window when the
        // hub restarted under it, and then had only `retries` tries, three seconds of pauses, to
        // outlast a restart that took four.
        let mut restart_seen: Option<std::time::Instant> = None;
        let mut last;
        let mut attempt: u32 = 0;
        let mut reread = false;
        // Keep serialization and local work between lookup chunks outside the wait.
        let lookup = path == "/results/lookup";
        loop {
            if attempt > 0 {
                let _pause =
                    lookup.then(|| crate::steps::waiting("the hub retry for POST /results/lookup"));
                std::thread::sleep((self.retry_pause * attempt).min(MAX_RETRY_PAUSE));
            }
            let _request =
                lookup.then(|| crate::steps::waiting("the hub for POST /results/lookup"));
            let restarting = match send() {
                Ok(response) => {
                    let status = response.status().as_u16();
                    let mut body = response.into_body();
                    let body = match success_body_limit.filter(|_| (200..=299).contains(&status)) {
                        Some(limit) => body.with_config().limit(limit).read_to_vec(),
                        None => body.read_to_vec(),
                    }
                    .map_err(|e| Error::Unreachable(format!("{path}: {e}")));
                    match body {
                        Ok(_) if status == 401 && !reread && self.reread_token() => {
                            reread = true;
                            eprintln!(
                                "ignite: the hub refused this machine's token at {path}; \
                                 sending it again with the token read again"
                            );
                            continue;
                        }
                        Ok(body) if status < 500 => return Ok(Answer { status, body }),
                        Ok(body) => {
                            last = format!("{status} {}", String::from_utf8_lossy(&body));
                            restarting_status(status)
                        }
                        Err(Error::Unreachable(message)) => {
                            last = message;
                            false
                        }
                        Err(error) => return Err(error),
                    }
                }
                Err(error) => {
                    last = error.to_string();
                    restarting_error(&error)
                }
            };
            attempt += 1;
            let since_restart = match restart_seen {
                Some(at) => at.elapsed(),
                None if restarting => {
                    restart_seen = Some(std::time::Instant::now());
                    Duration::ZERO
                }
                None => Duration::ZERO,
            };
            if !self.tries_again(attempt, restarting, since_restart) {
                break;
            }
        }
        Err(Error::Unreachable(format!(
            "the hub at {}{path}: {last}",
            self.base
        )))
    }

    /// Whether a request that has failed `attempt` times, the last time with a failure that
    /// looks like a restart if `restarting`, is sent again `elapsed` after its first failure that
    /// looked like a restart.
    pub(super) fn tries_again(&self, attempt: u32, restarting: bool, elapsed: Duration) -> bool {
        attempt <= self.retries || (restarting && elapsed < self.restart_window)
    }
}

/// Whether a status says that nothing listens behind the hub's proxy, as `tailscale serve`
/// answers while the hub restarts.
pub(crate) fn restarting_status(status: u16) -> bool {
    matches!(status, 502..=504)
}

/// Whether a failed request says that nothing listens at the hub's address yet: the connection
/// was refused, or cut before an answer, as when the hub stops mid-request. A hub that stops
/// while a request body is still being sent shows as a broken pipe.
fn restarting_error(error: &ureq::Error) -> bool {
    use std::io::ErrorKind;
    match error {
        ureq::Error::ConnectionFailed => true,
        ureq::Error::Io(io) => matches!(
            io.kind(),
            ErrorKind::ConnectionRefused
                | ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted
                | ErrorKind::BrokenPipe
                | ErrorKind::UnexpectedEof
        ),
        _ => false,
    }
}

#[test]
fn recovery_and_fleet_share_a_single_rollout_deadline_between_attempts() {
    for path in ["/tips/shared", "/fleet"] {
        assert_eq!(
            timeout(path, Duration::from_secs(110)).unwrap(),
            Duration::from_secs(40)
        );
        assert!(timeout(path, Duration::from_secs(150)).is_err());
    }
    for path in ["/listings/lookup", "/listings/store"] {
        assert_eq!(
            timeout(path, Duration::from_secs(110)).unwrap(),
            Duration::from_secs(190)
        );
        assert!(timeout(path, LISTING_DEADLINE).is_err());
    }
    assert_eq!(
        timeout("/tickets", Duration::from_secs(110)).unwrap(),
        REQUEST_TIMEOUT
    );
}
