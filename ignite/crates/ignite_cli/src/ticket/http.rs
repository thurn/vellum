//! The hub's HTTP client for the ticket verbs: where the hub is (`ignite.toml`), the write token,
//! and one request with the retry rules of the `tk` client it replaces.
//!
//! A request that failed before it was sent, or that is safe to repeat, is retried with a
//! growing pause until the retry budget is spent. A write that may have been applied is never
//! repeated unless it carries a `request_key` or a version precondition, which make a replay
//! harmless.

use std::fmt::{Display, Write as _};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use ignite_core::config::Config;
use ignite_core::protocol::client::{Exit, Reply};
use serde_json::{Value, json};

use super::patience::Patience;

/// A command that failed: the exit code and what to tell the caller.
#[derive(Debug)]
pub struct Failure {
    pub exit: Exit,
    pub message: String,
    /// The hub's JSON error body, when it sent one.
    pub body: Option<Value>,
}

impl Failure {
    pub fn new(exit: Exit, message: impl Display) -> Failure {
        Failure {
            exit,
            message: message.to_string(),
            body: None,
        }
    }

    /// The reply the client prints for this failure.
    pub fn into_reply(self) -> Reply {
        let json = self.body.unwrap_or_else(|| json!({"error": self.message}));
        Reply {
            exit: self.exit,
            text: self.message,
            json: Some(json),
            handle: None,
        }
    }
}

pub type Result<T> = std::result::Result<T, Failure>;

/// A usage or configuration error (exit 1).
pub fn usage(error: impl Display) -> Failure {
    Failure::new(Exit::Usage, error)
}

/// What a successful request returned.
pub struct Response {
    pub body: String,
}

impl Response {
    pub fn json(&self) -> Result<Value> {
        serde_json::from_str(&self.body).map_err(usage)
    }
}

/// The retry budget when `IGNITE_RETRY_FOR_S` does not say otherwise.
const DEFAULT_RETRY_S: f64 = 120.0;

/// How long a [`Hub::download`] waits with no byte arriving before it asks again.
const DEFAULT_STALL: Duration = Duration::from_secs(30);

/// One hub, as one machine's ticket commands see it.
pub struct Hub {
    /// `http://host:port/<project>/api`, without a trailing slash.
    base: String,
    agent: ureq::Agent,
    token: Option<String>,
    pub actor: String,
    /// The title the desktop app shows for the actor's session, sent with each write so the
    /// dashboard can name the session by its title (`ignite_daemon::session_title`).
    pub actor_title: Option<String>,
    pub retry_for: Duration,
    /// How long a download may go without receiving a byte.
    pub stall: Duration,
    /// In a cloud session (see `ignite_daemon::cloud`), `base` is the hub's cloud listener and
    /// `token` the session's work token, which every request carries, reads included. The
    /// requests the cloud listener has a route for are sent there ([`cloud_path`] and
    /// [`cloud_write`]); anything else is refused here with [`CLOUD_REFUSAL`].
    pub cloud: bool,
}

/// What a ticket command run in a cloud session is told when it asks for something the cloud
/// listener has no route for.
pub const CLOUD_REFUSAL: &str = "not available in a cloud session";

/// A request's query: each name and value.
pub type Query = Vec<(&'static str, String)>;

/// The cloud listener's route and query for a read of the private API's `path`: the ticket reads,
/// and an attachment's file, which the cloud listener finds by name in the ticket's chain.
pub fn cloud_path<'a>(path: &[&'a str]) -> Option<(Vec<&'a str>, Query)> {
    match path {
        ["tickets" | "graph" | "plan"] | ["tickets", _] => Some((path.to_vec(), Vec::new())),
        ["tickets", id, "attachments", name] => Some((
            vec!["attachments", name],
            vec![("ticket", (*id).to_owned())],
        )),
        _ => None,
    }
}

/// The cloud listener's route and query for a raw-bytes write of the private API: only
/// uploading an attachment (`POST /tickets/<id>/attachments`), which goes to
/// `POST /cloud/v1/attachments?ticket=<id>`. Every other raw-bytes write is refused.
pub fn cloud_bytes_write<'a>(path: &[&'a str]) -> Option<(Vec<&'a str>, Query)> {
    match path {
        ["tickets", id, "attachments"] => {
            Some((vec!["attachments"], vec![("ticket", (*id).to_owned())]))
        }
        _ => None,
    }
}

/// The cloud listener's route and body for a write of the private API. A `POST /batch` of a
/// single comment goes to `/comments`, and any other batch to `/tickets`, where the hub decides
/// what it refuses. A maintenance round's commands and a regression's go to the routes of the
/// same paths.
pub fn cloud_write(path: &[&str], body: &Value) -> Option<(&'static str, Value)> {
    let route = match path {
        ["maintenance", "context"] => "maintenance/context",
        ["maintenance", "apply"] => "maintenance/apply",
        ["regressions", "move"] => "regressions/move",
        ["regressions", "retire"] => "regressions/retire",
        ["batch"] => match body["ops"].as_array().map(Vec::as_slice) {
            Some([op]) if op["op"] == "comment" => {
                return Some(("comments", json!({"id": op["id"], "text": op["text"]})));
            }
            _ => "tickets",
        },
        _ => return None,
    };
    Some((route, body.clone()))
}

impl Hub {
    pub fn new(
        url: &str,
        project: &str,
        token: Option<String>,
        actor: String,
        retry_for: Duration,
    ) -> Hub {
        let base = format!("{}/{project}/api", url.trim_end_matches('/'));
        let mut config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0);
        if ["//127.0.0.1", "//localhost", "//[::1]"]
            .iter()
            .any(|local| url.contains(local))
        {
            config = config.proxy(None);
        }
        Hub {
            base,
            agent: config.build().into(),
            token,
            actor,
            actor_title: None,
            retry_for,
            stall: DEFAULT_STALL,
            cloud: false,
        }
    }

    /// The cloud session's hub: its cloud listener, with its work token, writing as its
    /// machine `cloud-<session>`.
    pub fn cloud(
        session: &ignite_core::protocol::cloud::CloudSessionFile,
        retry_for: Duration,
    ) -> Hub {
        let mut hub = Hub::new(
            &session.listener,
            "",
            Some(session.tokens.work_token.clone()),
            session.tokens.machine.clone(),
            retry_for,
        );
        hub.base = session.url("");
        // The cloud listener's certificate is checked against the system's trust store.
        hub.agent = ignite_daemon::cloud::agent(&session.listener, None);
        hub.cloud = true;
        hub
    }

    /// The hub named by the `ignite.toml` above `cwd`, with the token from `IGNITE_TOKEN`, the
    /// machine's identity that `ignite install` wrote (`machine.json` in `$IGNITE_HOME` or
    /// `~/.config/ignite`), or the file `token` beside it. Reads need no token, so a missing one is reported only when a
    /// write is attempted.
    pub fn load(cwd: &Path, actor: String, env: impl Fn(&str) -> Option<String>) -> Result<Hub> {
        let retry_for = env("IGNITE_RETRY_FOR_S")
            .and_then(|seconds| seconds.parse::<f64>().ok())
            .filter(|seconds| Duration::try_from_secs_f64(*seconds).is_ok())
            .unwrap_or(DEFAULT_RETRY_S);
        let cloud = ignite_daemon::cloud::CloudDir::from_env(&env)
            .load()
            .map_err(usage)?;
        if let Some(session) = cloud {
            return Ok(Hub::cloud(&session, Duration::from_secs_f64(retry_for)));
        }
        let (file, text) = find_config(cwd)?;
        let config = Config::parse(&file.display().to_string(), &text).map_err(usage)?;
        let ignite_home = env("IGNITE_HOME").map(PathBuf::from).or_else(|| {
            ignite_core::config::home_dir(|name| env(name).map(Into::into))
                .map(|home| home.join(".config").join("ignite"))
        });
        let token = env("IGNITE_TOKEN")
            .filter(|token| !token.is_empty())
            .or_else(|| machine_token(&ignite_home.clone()?.join("machine.json")))
            .or_else(|| std::fs::read_to_string(ignite_home?.join("token")).ok())
            .map(|token| token.trim().to_owned())
            .filter(|token| !token.is_empty());
        let actor_title = ignite_daemon::session_title::app_data(&env)
            .and_then(|dir| ignite_daemon::session_title::title(&dir, &actor, &env));
        let mut hub = Hub::new(
            &config.hub.url,
            &config.hub.project,
            token,
            actor,
            Duration::from_secs_f64(retry_for),
        );
        hub.actor_title = actor_title;
        Ok(hub)
    }

    /// `GET path?query`, retried while the hub is unreachable.
    pub fn get(&self, path: &[&str], query: &[(&str, String)]) -> Result<Response> {
        self.get_within(path, query, self.retry_for)
    }

    /// `GET` with its own retry budget, for a long poll that must give up by a deadline.
    pub fn get_within(
        &self,
        path: &[&str],
        query: &[(&str, String)],
        budget: Duration,
    ) -> Result<Response> {
        self.send(&self.url(path, query)?, None, true, budget, Patience::Brief)
    }

    /// `GET`, with each long poll allowed `wait` more than the hub holds it.
    pub fn poll(
        &self,
        path: &[&str],
        query: &[(&str, String)],
        wait: Duration,
    ) -> Result<Response> {
        self.send(
            &self.url(path, query)?,
            None,
            true,
            self.retry_for,
            Patience::Hold(wait),
        )
    }

    /// `GET` of a body that may be megabytes. A flat time limit would fail it on a slow
    /// connection however often it was repeated, so it fails only when bytes stop arriving, and
    /// it is then sent again at least once, whatever the retry budget.
    pub fn download(&self, path: &[&str], query: &[(&str, String)]) -> Result<Response> {
        self.send(
            &self.url(path, query)?,
            None,
            true,
            self.retry_for,
            Patience::Stall(self.stall),
        )
    }

    /// `POST path`. `replay_safe` says whether repeating the request after an unclear failure
    /// can do no harm.
    pub fn post(&self, path: &[&str], body: &Value, replay_safe: bool) -> Result<Response> {
        if self.cloud {
            let (route, body) = cloud_write(path, body).ok_or_else(|| usage(CLOUD_REFUSAL))?;
            let route: Vec<&str> = route.split('/').collect();
            return self.send(
                &self.join(&route, &[]),
                Some((WriteMethod::Post, &body)),
                replay_safe,
                self.retry_for,
                Patience::Brief,
            );
        }
        self.send(
            &self.url(path, &[])?,
            Some((WriteMethod::Post, body)),
            replay_safe,
            self.retry_for,
            Patience::Brief,
        )
    }

    /// `PUT path` with a version precondition, safe to replay after an unclear failure.
    pub fn put_versioned(&self, path: &[&str], body: &Value) -> Result<Response> {
        self.refuse_cloud_write()?;
        self.send(
            &self.url(path, &[])?,
            Some((WriteMethod::Put, body)),
            true,
            self.retry_for,
            Patience::Brief,
        )
    }

    /// `POST path?query` with raw bytes of `content_type` as the body, such as an image. It is
    /// sent again after an unclear failure, since the hub keeps an image uploaded twice to the
    /// same ticket under the same name once. In a cloud session, only attachment uploads are
    /// mapped through [`cloud_bytes_write`]; every other raw-bytes write is refused.
    pub fn post_bytes(
        &self,
        path: &[&str],
        query: &[(&str, String)],
        bytes: &[u8],
        content_type: &str,
    ) -> Result<Response> {
        let body = Body {
            method: WriteMethod::Post,
            bytes,
            content_type,
        };
        let url = if self.cloud {
            let (route, extra) = cloud_bytes_write(path).ok_or_else(|| usage(CLOUD_REFUSAL))?;
            let mut query = query.to_vec();
            query.extend(extra);
            self.join(&route, &query)
        } else {
            self.url(path, query)?
        };
        let raw = self.send_raw(&url, Some(body), true, self.retry_for, Patience::Brief)?;
        Ok(Response {
            body: String::from_utf8_lossy(&raw).into_owned(),
        })
    }

    /// `PUT path` with the file at `file` as the body, streamed, so a file of gigabytes is never
    /// held in memory. It is sent once: an upload takes as long as it takes, and repeating a
    /// large one after an unclear failure is the caller's choice.
    pub fn put_file(&self, path: &[&str], file: &Path) -> Result<Response> {
        let token = self
            .token
            .as_deref()
            .ok_or_else(|| usage("no write token: run `ignite install`, or set IGNITE_TOKEN"))?;
        let body =
            std::fs::File::open(file).map_err(|e| usage(format!("{}: {e}", file.display())))?;
        self.refuse_cloud_write()?;
        let url = self.url(path, &[])?;
        let result = self
            .agent
            .put(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .header("X-Actor", &self.actor)
            .header("Content-Type", "application/octet-stream")
            .send(body);
        let mut response = match result {
            Ok(response) => response,
            Err(error) => return Err(transport_failure(&error, true, &url)?),
        };
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|error| Failure::new(Exit::Unreachable, error))?;
        if (200..300).contains(&status) {
            Ok(Response { body: text })
        } else {
            Err(http_failure(status, &text))
        }
    }

    /// `GET path?query`, answering the body's bytes, such as an image.
    pub fn get_bytes(&self, path: &[&str], query: &[(&str, String)]) -> Result<Vec<u8>> {
        self.send_raw(
            &self.url(path, query)?,
            None,
            true,
            self.retry_for,
            Patience::Brief,
        )
    }

    /// `POST path` once, waiting at most `timeout`, for a report whose loss does no harm.
    /// Returns whether the hub accepted it.
    pub fn post_once(&self, path: &[&str], body: &Value, timeout: Duration) -> bool {
        let Some(token) = self.token.as_ref().filter(|_| !self.cloud) else {
            return false;
        };
        let Ok(url) = self.url(path, &[]) else {
            return false;
        };
        self.agent
            .post(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .header("X-Actor", &self.actor)
            .header("Content-Type", "application/json")
            .config()
            .timeout_global(Some(timeout))
            .build()
            .send(body.to_string().as_bytes())
            .is_ok_and(|response| response.status().is_success())
    }

    /// Refuses a write in a cloud session that the cloud listener has no route for.
    fn refuse_cloud_write(&self) -> Result<()> {
        if self.cloud {
            Err(usage(CLOUD_REFUSAL))
        } else {
            Ok(())
        }
    }

    fn url(&self, path: &[&str], query: &[(&str, String)]) -> Result<String> {
        if !self.cloud {
            return Ok(self.join(path, query));
        }
        // The hub caps a cloud session's search at a few short rows.
        if let (["tickets"], [("search", _), ..]) = (path, query) {
            return Ok(self.join(&["search"], query));
        }
        let (path, extra) = cloud_path(path).ok_or_else(|| usage(CLOUD_REFUSAL))?;
        let mut query = query.to_vec();
        query.extend(extra);
        Ok(self.join(&path, &query))
    }

    /// `base` with `path`'s segments and `query`, each encoded.
    fn join(&self, path: &[&str], query: &[(&str, String)]) -> String {
        let mut url = self.base.clone();
        for segment in path {
            url.push('/');
            url.push_str(&encode(segment));
        }
        for (index, (name, value)) in query.iter().enumerate() {
            url.push(if index == 0 { '?' } else { '&' });
            url.push_str(&encode(name));
            url.push('=');
            url.push_str(&encode(value));
        }
        url
    }

    fn send(
        &self,
        url: &str,
        body: Option<(WriteMethod, &Value)>,
        replay_safe: bool,
        budget: Duration,
        patience: Patience,
    ) -> Result<Response> {
        let encoded = body.map(|(_, value)| value.to_string());
        let body = body
            .zip(encoded.as_deref())
            .map(|((method, _), text)| Body {
                method,
                bytes: text.as_bytes(),
                content_type: "application/json",
            });
        let raw = self.send_raw(url, body, replay_safe, budget, patience)?;
        String::from_utf8(raw)
            .map(|body| Response { body })
            .map_err(usage)
    }

    fn send_raw(
        &self,
        url: &str,
        body: Option<Body<'_>>,
        replay_safe: bool,
        budget: Duration,
        patience: Patience,
    ) -> Result<Vec<u8>> {
        let authorization = match body {
            None if self.cloud => self.token.as_ref().map(|token| format!("Bearer {token}")),
            Some(_) => Some(format!(
                "Bearer {}",
                self.token.as_deref().ok_or_else(|| usage(
                    "no write token: run `ignite install`, or set IGNITE_TOKEN"
                ))?
            )),
            None => None,
        };
        let start = Instant::now();
        let mut delay = Duration::from_millis(200);
        // The agent reuses idle connections, and a server may close one just as a request is
        // written on it, which fails with an I/O error such as "Peer disconnected". A request
        // that can be repeated is sent once more at once on a fresh connection, whatever the
        // budget, as browsers do, so a zero budget does not turn that race into a failure.
        let mut resent = false;
        let mut repeated = false;
        loop {
            let left = budget.saturating_sub(start.elapsed());
            let limits = patience.limits(budget, left);
            let response = match (body, &authorization) {
                (Some(body), Some(authorization)) => {
                    let request = match body.method {
                        WriteMethod::Post => self.agent.post(url),
                        WriteMethod::Put => self.agent.put(url),
                    };
                    request
                        .header("Authorization", authorization)
                        .header("X-Actor", &self.actor)
                        .header("Content-Type", body.content_type)
                        .config()
                        .timeout_global(limits.whole)
                        .build()
                        .send(body.bytes)
                }
                (_, authorization) => {
                    let mut request = self.agent.get(url);
                    if let Some(authorization) = authorization {
                        request = request.header("Authorization", authorization);
                    }
                    request
                        .config()
                        .timeout_global(limits.whole)
                        .timeout_connect(limits.connect)
                        .timeout_per_read(limits.per_read)
                        .build()
                        .call()
                }
            };
            let failure = match response {
                Ok(mut response) => {
                    let status = response.status().as_u16();
                    let read = response
                        .body_mut()
                        .with_config()
                        .limit(64 * 1024 * 1024)
                        .read_to_vec();
                    match read {
                        Ok(body) if (200..300).contains(&status) => {
                            return Ok(body);
                        }
                        Ok(body) => {
                            let failure = http_failure(status, &String::from_utf8_lossy(&body));
                            if !(failure.exit == Exit::Unreachable && replay_safe) {
                                return Err(failure);
                            }
                            failure
                        }
                        Err(error) => transport_failure(&error, replay_safe, url)?,
                    }
                }
                Err(error) if replay_safe && !resent && matches!(error, ureq::Error::Io(_)) => {
                    resent = true;
                    continue;
                }
                Err(error) => transport_failure(&error, replay_safe, url)?,
            };
            let left = budget.saturating_sub(start.elapsed());
            // One slow attempt at a download can use up the whole budget.
            let first_download = matches!(patience, Patience::Stall(_)) && !repeated;
            if delay >= left && !first_download {
                thread::sleep(left);
                return Err(failure);
            }
            repeated = true;
            thread::sleep(delay);
            delay = (delay * 2).min(Duration::from_secs(10));
        }
    }
}

/// A request body: its bytes and their content type.
#[derive(Clone, Copy)]
struct Body<'a> {
    method: WriteMethod,
    bytes: &'a [u8],
    content_type: &'a str,
}

#[derive(Clone, Copy)]
enum WriteMethod {
    Post,
    Put,
}

/// An unreachable hub is retried when the request was never sent or can be repeated; any other
/// failure to talk to it ends the command.
fn transport_failure(error: &ureq::Error, replay_safe: bool, url: &str) -> Result<Failure> {
    let before_send = matches!(
        error,
        ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
            | ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect)
    ) || matches!(error, ureq::Error::Io(io) if io.kind() == std::io::ErrorKind::ConnectionRefused);
    match error {
        ureq::Error::Timeout(_)
        | ureq::Error::Io(_)
        | ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed => {
            let mut message = format!("hub unavailable: {error}");
            if let Some(hint) = ignite_core::tailnet::diagnose_url(
                url,
                ignite_core::tailnet::FailureKind::ConnectOrTls,
            ) {
                message = format!("{message}. {hint}");
            }
            let failure = Failure::new(Exit::Unreachable, message);
            if replay_safe || before_send {
                Ok(failure)
            } else {
                Err(failure)
            }
        }
        _ => Err(usage(error)),
    }
}

/// A refused request: 409 is a conflict (exit 3), 5xx an unreachable hub (exit 4) and anything
/// else a usage error.
fn http_failure(status: u16, body: &str) -> Failure {
    let parsed: Option<Value> = serde_json::from_str(body).ok();
    let exit = match status {
        409 => Exit::Conflict,
        500..=599 => Exit::Unreachable,
        _ => Exit::Usage,
    };
    let message = match parsed.as_ref().and_then(|body| body["error"].as_str()) {
        Some(detail) => format!("hub returned HTTP {status}: {detail}"),
        None if status == 401 => "hub returned HTTP 401: it does not accept this token. In a \
                                  cloud session, put what you wanted to file in your final \
                                  message; on a fleet machine, run `ignite doctor`"
            .to_owned(),
        None => format!("hub returned HTTP {status}"),
    };
    Failure {
        exit,
        message,
        body: parsed,
    }
}

/// The write token in the machine's identity file, if it has one.
fn machine_token(path: &Path) -> Option<String> {
    let identity: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    identity.get("token")?.as_str().map(str::to_owned)
}

/// The text of the `ignite.toml` in `cwd` or the nearest directory above it.
pub fn find_config(cwd: &Path) -> Result<(PathBuf, String)> {
    for directory in cwd.ancestors() {
        let file = directory.join("ignite.toml");
        match std::fs::read_to_string(&file) {
            Ok(text) => return Ok((file, text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(usage(format!("{}: {error}", file.display()))),
        }
    }
    Err(usage("no ignite.toml found above the working directory"))
}

/// Percent-encodes everything but unreserved characters.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server that closes the first connection without answering, as one closing an idle
    /// connection does just as a request arrives, and answers the second.
    fn closes_the_first_connection() -> String {
        use std::io::{Read as _, Write as _};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            for (index, stream) in listener.incoming().take(2).enumerate() {
                let mut stream = stream.unwrap();
                let mut head = [0; 4096];
                let _ = stream.read(&mut head);
                if index == 1 {
                    let _ = stream.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                    );
                }
            }
        });
        format!("http://127.0.0.1:{port}")
    }

    #[test]
    fn a_read_on_a_connection_the_server_closed_is_sent_again_with_no_budget() {
        let hub = Hub::new(
            &closes_the_first_connection(),
            "pj",
            None,
            "a".into(),
            Duration::ZERO,
        );
        assert_eq!(hub.get_bytes(&["tickets"], &[]).unwrap(), b"ok");
    }

    #[test]
    fn urls_encode_segments_and_query_values() {
        let hub = Hub::new("http://h:1/", "pj", None, "a".into(), Duration::ZERO);
        let url = hub
            .url(&["tickets", "a b"], &[("search", "x&y=z".into())])
            .unwrap();
        assert_eq!(url, "http://h:1/pj/api/tickets/a%20b?search=x%26y%3Dz");
    }

    #[test]
    fn statuses_map_to_the_shared_exit_codes() {
        assert_eq!(http_failure(409, "{}").exit, Exit::Conflict);
        assert_eq!(http_failure(503, "").exit, Exit::Unreachable);
        let unexplained = http_failure(401, "{}").message;
        assert!(unexplained.contains("final message"), "{unexplained}");
        let refused = http_failure(404, r#"{"error": "Ticket x not found"}"#);
        assert_eq!(refused.exit, Exit::Usage);
        assert_eq!(refused.message, "hub returned HTTP 404: Ticket x not found");
    }

    /// Every kind of operation goes to the cloud listener, which decides what it refuses. A batch
    /// with a close in it used to be refused before it was sent.
    #[test]
    fn any_batch_goes_to_the_cloud_ticket_route() {
        let batch = json!({"if": [{"id": "T1", "version": 4}], "ops": [
            {"op": "create", "fields": {"title": "Shard"}},
            {"op": "dep_remove", "id": "T1", "on": "T3"},
            {"op": "close", "id": "T2", "reason": "done"},
        ]});
        assert_eq!(cloud_write(&["batch"], &batch), Some(("tickets", batch)));
        assert_eq!(cloud_write(&["fleet", "settings"], &json!({})), None);
    }

    /// A maintenance round's commands reach routes the cloud listener serves, so a cloud round
    /// is not refused them.
    #[test]
    fn maintenance_commands_map_to_cloud_routes() {
        use ignite_core::protocol::cloud::{CLOUD_PREFIX, cloud_route};
        let body = json!({"round": "T1"});
        for verb in ["context", "apply"] {
            let (route, sent) = cloud_write(&["maintenance", verb], &body).unwrap();
            assert_eq!(sent, body);
            assert!(cloud_route("POST", &format!("{CLOUD_PREFIX}/{route}")).is_some());
        }
        assert!(cloud_path(&["fleet"]).is_none());
    }

    #[test]
    fn a_cloud_search_goes_to_the_cloud_search_route() {
        use ignite_core::protocol::cloud::cloud_route;
        let mut hub = Hub::new("http://h:1", "pj", None, "cloud-s".into(), Duration::ZERO);
        hub.base = "http://h:1/cloud/v1".to_owned();
        hub.cloud = true;
        let query = [("search", "row.rs".to_owned()), ("status", "open".into())];
        let url = hub.url(&["tickets"], &query).unwrap();
        assert_eq!(url, "http://h:1/cloud/v1/search?search=row.rs&status=open");
        assert!(cloud_route("GET", "/cloud/v1/search").is_some());
        let url = hub.url(&["tickets"], &query[1..]).unwrap();
        assert_eq!(url, "http://h:1/cloud/v1/tickets?status=open");
    }

    #[test]
    fn only_attachment_uploads_map_through_cloud_bytes_write() {
        use ignite_core::protocol::cloud::{CLOUD_PREFIX, cloud_route};
        let (route, query) = cloud_bytes_write(&["tickets", "E1", "attachments"]).unwrap();
        assert_eq!(route, vec!["attachments"]);
        assert_eq!(query, vec![("ticket", "E1".to_owned())]);
        assert!(cloud_route("POST", &format!("{CLOUD_PREFIX}/{}", route.join("/"))).is_some());
        assert!(cloud_bytes_write(&["tickets", "E1", "other"]).is_none());
        assert!(cloud_bytes_write(&["attachments"]).is_none());
    }
}
