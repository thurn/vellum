//! A cloud session's commands. The first, `ignite start <ticket> --cloud-code <code>
//! --cloud-hub <address>`, trades the one-time code from the session's prompt for the session's
//! tokens at the hub's cloud listener, saves them where only the container's user can read them
//! (`ignite_daemon::cloud`), and claims the ticket.
//!
//! From then on the ticket commands in the container read through the cloud listener (see
//! `ticket::http::Hub::cloud`), and every verb that goes to a daemon goes to the session's own
//! ([`send`]). The container has no login service, so the first command that needs the daemon
//! starts it, as a process that outlives the command (`crate::cloud_daemon`). It serves every
//! command that comes while it runs, and ends once it has answered them all. If it is killed,
//! one of the commands it served starts the next one and goes on ([`until_admitted`]).
//!
//! A `land` goes on when its command is killed, and the next `ignite land` joins it
//! (`crate::cloud_landing`). Any other verb is stopped when its command goes away.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ignite_core::ids::SessionId;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::cloud::{CloudProvider, CloudSessionFile};
use ignite_daemon::cloud::{CloudDir, exchange};
use ignite_daemon::cloud_hub::CloudHub;
use ignite_daemon::cloud_progress::{CheckoutStep, ProgressSink};
use ignite_os::ipc::Ipc as _;

use crate::cloud_daemon::Notes;
use crate::cloud_landing::{self, Joined};

/// How long a command waits for its verb: the work token's longest life.
const CLOUD_WAIT_S: u32 = 24 * 60 * 60;

/// The cloud session saved in this container, or `None` outside a cloud session. A saved file
/// that cannot be read is an error, so a broken session never falls back to a daemon or the
/// hub's private API.
pub fn session() -> std::result::Result<Option<CloudSessionFile>, Reply> {
    let env = |name: &str| std::env::var(name).ok();
    CloudDir::from_env(env)
        .load()
        .map_err(|error| failed(&error))
}

/// The provider of the cloud session saved in this container: Claude's when none is saved or
/// the saved one cannot be read.
pub fn provider() -> CloudProvider {
    match session() {
        Ok(Some(session)) => CloudProvider::of(&session.tokens.session),
        _ => CloudProvider::Claude,
    }
}

/// `ignite start <ticket> --cloud-code <code> --cloud-hub <listener>`.
///
/// The code is traded before anything is built. That tells the hub at once that the session has
/// its container, so a build cannot outlast the code (on 2026-12-23 a session that built `ignite`
/// three times took 27 of the code's 30 minutes), and a session whose code has expired ends
/// without building. The newer `ignite` then finds the tokens this one saved.
pub fn start(ticket: &str, code: &str, listener: &str, cwd: PathBuf) -> Reply {
    let env = |name: &str| std::env::var(name).ok();
    let dir = CloudDir::from_env(env);
    let traded = match trade(&dir, ticket, code, listener, own_transcript(env)) {
        Ok(traded) => traded,
        Err(reply) => return reply,
    };
    let hub: Arc<dyn ProgressSink> = Arc::new(CloudHub::new(traded.0.clone()));
    if let Some(reply) = crate::cloud_version::run_newest(&cwd, "start", Some(&hub), None) {
        return reply;
    }
    claim_with(&dir, &traded, ticket, |id| {
        let session = match session() {
            Ok(Some(session)) => session,
            Ok(None) => return Reply::text(Exit::Usage, "failed   the session was not saved"),
            Err(reply) => return reply,
        };
        let request = Request {
            verb: "start".to_owned(),
            args: vec![id.to_owned()],
            cwd,
            session: None,
            wait_s: CLOUD_WAIT_S,
            pid: Some(std::process::id()),
        };
        send(&session, request, true, false)
    })
}

/// What the shell's time limit does to a landing, and what the session does then.
const LANDING_GOES_ON: &str = "\n\
     cloud    If the shell stops this command, as at its two-hour limit, the landing goes on. Run \
     ignite land again at once: it joins that landing. Only ignite stop ends it.";

/// What a cloud session is told before a verb that takes minutes or hours. A Claude session
/// runs the verb in the background and is woken by its result. A Codex Cloud thread's shell
/// stays attached to it, and ending the turn would end the verb.
pub(crate) fn wake_notice(verb: &str, provider: CloudProvider) -> Option<String> {
    matches!(verb, "check" | "land" | "test").then(|| match provider {
        CloudProvider::Claude => format!(
            "cloud    Running ignite {verb}; the result will wake this session — end your turn now (no Monitor or sleep).{}",
            if verb == "land" { LANDING_GOES_ON } else { "" }
        ),
        CloudProvider::Codex => format!(
            "cloud    Running ignite {verb}. Wait for it to exit in this turn. Ending the turn ends it.\n\
             cloud    Keep waiting after two hours from turn start while this attached verb reports progress.\n\
             cloud    The shell invocation has its own two-hour timeout. If the shell tool \
             returns while the verb runs, keep reading the same command.\n\
             cloud    Other commands have a two-hour allowance from turn start. \
             The work token expires 24 hours after claim.{}",
            if verb == "land" { LANDING_GOES_ON } else { "" }
        ),
    })
}

/// Why a long verb whose output goes to a pipe is refused in a cloud session, or `None` to run
/// it. A cloud worker on 2026-12-04 ran `ignite land ... 2>&1 | tail -15`, and `tail` held back
/// every step for the hour the landing ran, so the worker saw an empty output file and could not
/// tell a working landing from a stuck one. The cloud-worker guide already said never to pipe
/// these verbs. Refused at once, the verb ends before the filter waits on it, so the refusal
/// itself reaches the worker. `--json` output is meant for another program and is left alone.
/// A Codex Cloud thread is never refused: its shell tool may itself read a command's output
/// through a pipe, and it waits on the attached command, whose whole output it sees at the end.
pub(crate) fn piped_refusal(
    verb: &str,
    piped: bool,
    json: bool,
    provider: CloudProvider,
) -> Option<Reply> {
    let long = wake_notice(verb, provider).is_some();
    (piped && !json && long && provider == CloudProvider::Claude).then(|| {
        Reply::text(
            Exit::Usage,
            format!(
                "refused  ignite {verb} in a cloud session prints each step as it happens, and a \
                 pipe (such as `| tail` or `| head`) holds them all back until it ends\n\
                 next     run `ignite {verb}` with no pipe, as a background command, and end your \
                 turn: the result wakes you"
            ),
        )
    })
}

/// Why `args` (the words after the program name) is refused in a cloud session, or `None` to
/// run it: the command reads or changes the fleet itself ([`ignite_core::hub_commands`]), which
/// the session's token does not reach. Refused here, the worker is told to hand the ticket to a
/// fleet machine instead of a bare "not available". Dispatch reads the same table to keep tickets
/// that name these commands off the cloud.
pub(crate) fn hub_command_refusal<S: AsRef<str>>(args: &[S]) -> Option<Reply> {
    use ignite_core::hub_commands::{HUB_CAPABILITY, refused};
    refused(args).map(|command| {
        let text = command.text();
        Reply::text(
            Exit::Usage,
            format!(
                "refused  {text} reads the hub's private data, which a cloud session cannot reach\n\
                 next     finish what you can, then `ignite release --needs {HUB_CAPABILITY} -m \
                 <note>` so that a fleet machine runs it"
            ),
        )
    })
}

/// Whether this process's standard output is a pipe rather than a file or a terminal.
#[cfg(target_os = "linux")]
fn stdout_is_pipe() -> bool {
    use std::os::fd::AsFd as _;
    use std::os::unix::fs::FileTypeExt as _;
    std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .map(std::fs::File::from)
        .and_then(|file| file.metadata())
        .is_ok_and(|metadata| metadata.file_type().is_fifo())
}

/// Cloud sessions run on Linux only; elsewhere nothing is refused.
#[cfg(not(target_os = "linux"))]
fn stdout_is_pipe() -> bool {
    false
}

/// How long a command keeps asking for a daemon that admits it, counting only its pauses.
const ADMIT_FOR: Duration = Duration::from_mins(5);

/// The first pause before asking again; it doubles up to [`MAX_PAUSE`].
const FIRST_PAUSE: Duration = Duration::from_millis(100);
const MAX_PAUSE: Duration = Duration::from_secs(2);

/// Sends `request` to the session's daemon, starting one when none listens, and waits for the
/// verb to end. It uses the saved session ID except for verbs in
/// [`crate::client::UNRECORDED_VERBS`], which take the ID as an argument so they never replace
/// the session's running command record. When no daemon listens, those verbs run in this process
/// and serve nobody else ([`ignite_daemon::server::serve_alone`]).
///
/// A `land` joins the landing that already runs in this container, if one does. Otherwise it
/// first runs the release branch's `ignite` in its place when this one is older
/// ([`crate::cloud_version::run_newest`]).
pub fn send(
    session: &CloudSessionFile,
    mut request: Request,
    show_steps: bool,
    json: bool,
) -> Reply {
    let provider = CloudProvider::of(&session.tokens.session);
    if let Some(refused) = piped_refusal(&request.verb, stdout_is_pipe(), json, provider) {
        return refused;
    }
    match SessionId::new(session.tokens.session.as_str()) {
        Ok(_) if crate::client::UNRECORDED_VERBS.contains(&request.verb.as_str()) => {
            request.session = None;
        }
        Ok(id) => request.session = Some(id),
        Err(error) => return Reply::text(Exit::Usage, format!("failed   {error}")),
    }
    request.wait_s = CLOUD_WAIT_S;
    let say = |line: &str| {
        if json {
            eprintln!("{line}");
        } else {
            print_now(line);
        }
    };
    let notice = wake_notice(&request.verb, provider).filter(|_| !json);
    if request.verb != "land" {
        return deliver(session, &request, show_steps, notice, &say);
    }
    let home = crate::cloud_daemon::home();
    let joined = cloud_landing::to_join(&home);
    // The session may have started hours ago, so each landing starts on the current `ignite`.
    if joined.is_none() {
        let hub: Arc<dyn ProgressSink> = Arc::new(CloudHub::new(session.clone()));
        if let Some(reply) =
            crate::cloud_version::run_newest(&request.cwd, "land", Some(&hub), Some(session))
        {
            return reply;
        }
    }
    let waiting = cloud_landing::Waiting::begin(&home);
    let join = |joined: &Joined, notice: Option<String>| {
        say(&joined.notice());
        let wait = Request {
            verb: "wait".to_owned(),
            args: vec![joined.handle().to_string()],
            ..request.clone()
        };
        deliver(session, &wait, show_steps, notice, &say)
    };
    let reply = match joined {
        Some(joined) => join(&joined, notice),
        None => match deliver(session, &request, show_steps, notice, &say) {
            // Another `ignite land` began meanwhile, and the daemon refused this one.
            refused if refused.exit == Exit::Conflict => match cloud_landing::to_join(&home) {
                Some(running @ Joined::Running(_)) => join(&running, None),
                _ => refused,
            },
            reply => reply,
        },
    };
    if !ignite_daemon::server::is_not_admitted(&reply) {
        waiting.answered();
    }
    reply
}

/// Sends `request` to the session's daemon as [`send`] does, printing `notice` first.
///
/// The daemon can be killed while the verb runs. This command then goes on without it: see
/// [`until_admitted`].
fn deliver(
    session: &CloudSessionFile,
    request: &Request,
    show_steps: bool,
    mut notice: Option<String>,
    say: &dyn Fn(&str),
) -> Reply {
    let alone = crate::client::UNRECORDED_VERBS.contains(&request.verb.as_str());
    let _notes = Notes::show();
    let socket = ignite_daemon::server::default_socket();
    let socket = socket.to_string_lossy();
    let once = |request: &Request| {
        match ignite_os::Native.listen(&socket) {
            Ok(listener) if alone => {
                return match start_daemon(session, &request.cwd) {
                    Ok(daemon) => {
                        ignite_daemon::server::serve_alone(&daemon.server, listener, request)
                    }
                    Err(error) => failed(&error),
                };
            }
            // Nobody listens.
            Ok(listener) => {
                drop(listener);
                let _step = (request.verb == "start").then(|| {
                    let hub: Arc<dyn ProgressSink> = Arc::new(CloudHub::new(session.clone()));
                    CheckoutStep::begin(&hub, "checkout-daemon")
                });
                if let Err(reply) = crate::cloud_daemon::launch(&request.cwd) {
                    return reply;
                }
                for line in ignite_daemon::cloud_interrupted::take(&crate::cloud_daemon::home()) {
                    say(&line);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {}
            Err(error) => return crate::cloud_daemon::cannot_serve(&socket, &error),
        }
        if let Some(notice) = notice.take() {
            say(&notice);
        }
        crate::client::send_cloud(request, show_steps)
    };
    until_admitted(request, once, std::thread::sleep)
}

/// Prints `line` on standard output at once, for a worker that reads the output of a command
/// that still runs.
pub(crate) fn print_now(line: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// Sends `request` with `once`, which starts a daemon when no command serves one, until a
/// daemon has answered it.
///
/// When the daemon died while this command's verb ran, `once` answers that nobody admits its wait
/// for the verb's handle. The next `once` then starts a daemon and waits on that handle: a `check`
/// or `land` runs in a process of its own and may still be going. Any other verb died with the
/// daemon, which the wait answers as incomplete, and `request` is sent again. Its checks that had
/// passed come back from the result cache.
fn until_admitted(
    request: &Request,
    mut once: impl FnMut(&Request) -> Reply,
    mut sleep: impl FnMut(Duration),
) -> Reply {
    let mut asked = request.clone();
    let mut paused = Duration::ZERO;
    let mut pause = FIRST_PAUSE;
    loop {
        let reply = once(&asked);
        let waited_again = asked.verb == "wait" && request.verb != "wait";
        if waited_again && is_incomplete(&reply) {
            asked = request.clone();
            continue;
        }
        if !ignite_daemon::server::is_not_admitted(&reply) || paused >= ADMIT_FOR {
            return reply;
        }
        if let Some(handle) = &reply.handle {
            asked = Request {
                verb: "wait".to_owned(),
                args: vec![handle.to_string()],
                ..request.clone()
            };
        }
        sleep(pause);
        paused += pause;
        pause = (pause * 2).min(MAX_PAUSE);
    }
}

/// Whether `reply` is that of a verb that died with its daemon and was not run again
/// ([`ignite_daemon::handles::incomplete`]).
fn is_incomplete(reply: &Reply) -> bool {
    reply
        .json
        .as_ref()
        .is_some_and(|json| json["incomplete"] == true)
}

/// The session's daemon for the checkout that holds `cwd`.
pub(crate) fn start_daemon(
    session: &CloudSessionFile,
    cwd: &std::path::Path,
) -> ignite_core::traits::Result<ignite_daemon::main::CloudDaemon> {
    let (file, _) = crate::ticket::http::find_config(cwd)
        .map_err(|failure| ignite_core::traits::Error::Invalid(failure.into_reply().text))?;
    let checkout = file.parent().map_or_default(std::path::Path::to_path_buf);
    let repo = ignite_daemon::update::main_checkout(&checkout);
    let ignite = std::env::current_exe()
        .and_then(ignite_os::paths::canonicalize)
        .unwrap_or_default();
    let version = ignite_daemon::update::ExecutableStore::version_of(&ignite)
        .map_or_else(|| "unknown".to_owned(), |commit| commit.to_string());
    let options = ignite_daemon::main::cloud_options(repo, ignite, version);
    ignite_daemon::main::Daemon::start_cloud(options, session)
}

/// The session's saved tokens, and how it came by them, for the first line `ignite start` prints.
type Traded = (CloudSessionFile, &'static str);

/// What a session whose code the hub refuses is told. Its launch was given back while it waited
/// for a container, so it has no ticket, and it holds a container that another session needs.
const REFUSED_CODE_NEXT: &str = "next     end this session now and run nothing else: it holds no \
                                 ticket, and the ticket goes to another worker";

/// The transcript ID of the Claude Code process that runs this command.
fn own_transcript(env: impl Fn(&str) -> Option<String>) -> Option<String> {
    env("CLAUDE_CODE_SESSION_ID").filter(|id| !id.trim().is_empty())
}

/// Trades `code` for the session's tokens and saves them in `dir`, or finds those that an
/// earlier start of the same ticket saved. Either way `transcript`, the worker's own ID, is saved
/// with them.
fn trade(
    dir: &CloudDir,
    ticket: &str,
    code: &str,
    listener: &str,
    transcript: Option<String>,
) -> Result<Traded, Reply> {
    match exchange(listener, code) {
        Ok(mut session) => {
            session.transcript = transcript;
            // Saved even when the code was for another ticket: it is spent, and the hub
            // accepts the tokens for the ticket they were minted for only.
            dir.save(&session).map_err(|error| failed(&error))?;
            Ok((session, "saved its tokens in"))
        }
        // The code trades once, and an earlier start that failed after trading it, such as
        // one whose tree could not be leased, has already saved the tokens. A retry for the
        // same ticket uses those, so the session can recover without a new code.
        Err(error @ ignite_core::traits::Error::Invalid(_)) => match dir.load() {
            Ok(Some(mut saved))
                if saved
                    .tokens
                    .ticket
                    .as_str()
                    .eq_ignore_ascii_case(ticket.trim()) =>
            {
                // The start that saved them may have been an older `ignite`, which saved no
                // transcript, or have run in a process that was resumed under another ID.
                if transcript.is_some() && saved.transcript != transcript {
                    saved.transcript = transcript;
                    dir.save(&saved).map_err(|error| failed(&error))?;
                }
                Ok((saved, "uses the tokens an earlier start saved in"))
            }
            Ok(None) => {
                let refused = failed(&error);
                Err(Reply::text(
                    refused.exit,
                    format!("{}\n{REFUSED_CODE_NEXT}", refused.text),
                ))
            }
            _ => Err(failed(&error)),
        },
        Err(error) => Err(failed(&error)),
    }
}

/// [`start`] without the newer build: trades the code, saving in `dir`, and then claims the
/// ticket with `claim`.
#[cfg(test)]
pub fn start_with(
    dir: &CloudDir,
    ticket: &str,
    code: &str,
    listener: &str,
    claim: impl FnOnce(&str) -> Reply,
) -> Reply {
    match trade(dir, ticket, code, listener, None) {
        Ok(traded) => claim_with(dir, &traded, ticket, claim),
        Err(reply) => reply,
    }
}

/// Claims the ticket that the tokens `traded` are for with `claim`, when it is `ticket`.
fn claim_with(
    dir: &CloudDir,
    (session, verb): &Traded,
    ticket: &str,
    claim: impl FnOnce(&str) -> Reply,
) -> Reply {
    let granted = session.tokens.ticket.as_str();
    let saved = format!(
        "cloud    session {} {verb} {}",
        session.tokens.session,
        dir.file().display()
    );
    if !granted.eq_ignore_ascii_case(ticket.trim()) {
        return Reply::text(
            Exit::Usage,
            format!(
                "{saved}\nfailed   the code was for ticket {granted}, not {ticket}\n\
                 next     ignite start {granted}"
            ),
        );
    }
    let claimed = claim(granted);
    // The cloud worker's rules come before the brief rather than as a pointer after it. A
    // brief runs to tens of kilobytes, which the session's shell keeps in a file and shows only
    // the start of, and a worker that never read the rules ran `ignite land` in the
    // foreground, where the shell stopped it at 30 minutes.
    let text = match ignite_core::guide::topic("cloud-worker") {
        Some(guide) if claimed.exit == Exit::Success => format!(
            "{saved}\n\n{}\n{}",
            ignite_core::guide::text_for(guide, CloudProvider::of(&session.tokens.session))
                .trim_end(),
            claimed.text.trim_end()
        ),
        _ => format!("{saved}\n{}", claimed.text.trim_end()),
    };
    Reply {
        exit: claimed.exit,
        text,
        json: claimed.json,
        handle: claimed.handle,
    }
}

pub(crate) fn failed(error: &ignite_core::traits::Error) -> Reply {
    let exit = match error {
        ignite_core::traits::Error::Unreachable(_) => Exit::Unreachable,
        _ => Exit::Usage,
    };
    Reply::text(exit, format!("failed   {error}"))
}

#[cfg(test)]
#[path = "cloud_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cloud_admission_tests.rs"]
mod admission_tests;
