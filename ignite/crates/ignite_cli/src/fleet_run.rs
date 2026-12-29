//! A cloud session's `ignite run` whose hang limit is longer than its container holds a command,
//! and `ignite wait fleet-<id>` for one (see `ignite_daemon::delegate::cloud_run`). Both go to the
//! hub's cloud listener directly, not to the session's daemon, because the command runs on a
//! fleet machine.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::cloud::{CloudProvider, CloudSessionFile};
use ignite_core::protocol::delegation::DelegationRequest;
use ignite_core::time::SystemClock;
use ignite_core::traits::Result;
use ignite_daemon::cloud_hub::CloudHub;
use ignite_daemon::delegate::cloud_run::{self, HANDLE_PREFIX, Poll, RunHub};
use ignite_daemon::delegate::session;

/// Whether this cloud session's `ignite run` with the daemon's arguments `args` runs on a fleet
/// machine.
pub fn goes_to_fleet(args: &[String]) -> bool {
    cloud_run::goes_to_fleet(args)
}

/// Whether `handle` names a fleet run.
pub fn is_handle(handle: &str) -> bool {
    handle.starts_with(HANDLE_PREFIX)
}

/// `ignite run` on a fleet machine, for the checkout that holds `cwd`.
pub fn start(cloud: &CloudSessionFile, args: &[String], cwd: &Path) -> Reply {
    let hub = match Listener::new(cloud, cwd) {
        Ok(hub) => hub,
        Err(reply) => return reply,
    };
    notice(cloud);
    let reply = cloud_run::start(&hub, &hub.tree, args, &SystemClock, &mut say);
    reply.unwrap_or_else(|| {
        Reply::text(
            Exit::Usage,
            "failed   this run's hang limit does not need a fleet machine",
        )
    })
}

/// `ignite wait fleet-<id>`.
pub fn wait(cloud: &CloudSessionFile, handle: &str, cwd: &Path) -> Reply {
    let hub = match Listener::new(cloud, cwd) {
        Ok(hub) => hub,
        Err(reply) => return reply,
    };
    notice(cloud);
    cloud_run::wait(&hub, &hub.tree, handle, &SystemClock, &mut say)
}

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// What a session is told before it waits: as before a long verb (see `crate::cloud`).
fn notice(cloud: &CloudSessionFile) {
    say(match CloudProvider::of(&cloud.tokens.session) {
        CloudProvider::Claude => {
            "cloud    Running on a fleet machine; the result will wake this session — end your \
             turn now (no Monitor or sleep)."
        }
        CloudProvider::Codex => {
            "cloud    Running on a fleet machine. Wait for this command to exit in this turn."
        }
    });
}

/// The hub's cloud listener and the session's checkout.
struct Listener<'a> {
    cloud: &'a CloudSessionFile,
    hub: Arc<CloudHub>,
    /// The checkout's root.
    tree: PathBuf,
    /// The ref the ticket's saved work goes to, and the integration branch's remote-tracking ref
    /// its commits start after.
    branch: String,
    base: String,
    /// Where the bundle is written while it is sent, beside the session daemon's own.
    scratch: PathBuf,
}

impl<'a> Listener<'a> {
    fn new(cloud: &'a CloudSessionFile, cwd: &Path) -> std::result::Result<Self, Reply> {
        let failed = |text: String| Reply::text(Exit::Usage, format!("failed   {text}"));
        let (file, text) = crate::ticket::http::find_config(cwd)
            .map_err(crate::ticket::http::Failure::into_reply)?;
        let config = ignite_core::config::Config::parse(&file.display().to_string(), &text)
            .map_err(|error| failed(error.to_string()))?;
        let tree = ignite_git::tracked::toplevel(cwd).map_err(|error| failed(error.to_string()))?;
        let hub = Arc::new(CloudHub::new(cloud.clone()));
        let repository = &config.repository;
        let branch = format!("{}{}", repository.saved_prefix(), hub.ticket_id());
        let base = ignite_core::refname::tracking_ref(&repository.remote, &repository.staging);
        let scratch = ignite_daemon::update::Home::from_env().root.join("bundles");
        Ok(Listener {
            cloud,
            hub,
            tree,
            branch,
            base,
            scratch,
        })
    }
}

impl RunHub for Listener<'_> {
    fn save_head(&self) -> std::result::Result<Commit, String> {
        use ignite_daemon::cloud_save::{HeadSaved, save_head};
        match save_head(
            &self.hub,
            &self.tree,
            &self.branch,
            &self.base,
            &self.scratch,
        )? {
            HeadSaved::Already { head: commit, .. }
            | HeadSaved::OnBase(commit)
            | HeadSaved::Sent { commit, .. } => Ok(commit),
        }
    }

    fn submit(&self, request: &DelegationRequest) -> Result<String> {
        session::submit(self.cloud, request)
    }

    fn read(&self, id: &str) -> Result<Poll> {
        session::read(self.cloud, id)
    }

    fn beat(&self) {
        let _ = self.hub.report_progress("run");
    }
}
