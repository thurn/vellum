//! Which landing `ignite land` waits for in a cloud session, when it starts none.
//!
//! A landing outlives the command that started it (see [`crate::cloud_daemon`]). A container has
//! one checkout and works on one ticket, so the next `ignite land` there joins the landing that
//! runs, or answers with the result of one that landed while no command waited for it. Without
//! that, a worker whose landing had just succeeded would be told that it no longer holds the
//! checkout.

use std::path::{Path, PathBuf};

use ignite_core::ids::Handle;
use ignite_core::time::{SystemClock, Timestamp};
use ignite_core::traits::Clock as _;
use ignite_store::local::handles;

/// The file in the Ignite home that says when the last `ignite land` began to wait. The command
/// deletes it once it has a result, so it remains only when the command was killed.
const WAITING: &str = "land-waiting";

/// A landing that `ignite land` waits for in place of starting one.
#[derive(Debug, PartialEq)]
pub enum Joined {
    Running(Handle),
    /// It landed after the command that waited for it was killed.
    Landed(Handle),
}

impl Joined {
    pub fn handle(&self) -> &Handle {
        match self {
            Joined::Running(handle) | Joined::Landed(handle) => handle,
        }
    }

    /// What the command says before it waits.
    pub fn notice(&self) -> String {
        match self {
            Joined::Running(handle) => format!(
                "cloud    {handle} is landing this ticket already. This command waits for it and \
                 starts no second landing; `ignite stop {handle}` ends it."
            ),
            Joined::Landed(handle) => {
                format!("cloud    {handle} finished while no command waited for it. Its result:")
            }
        }
    }
}

/// The landing that `ignite land` joins in the container whose Ignite home is `home`.
pub fn to_join(home: &Path) -> Option<Joined> {
    let database = home.join("daemon.db");
    if !database.exists() {
        return None;
    }
    let conn = ignite_store::local::open(&database).ok()?;
    let running = handles::running(&conn)
        .ok()?
        .into_iter()
        .filter(|row| row.verb == "land")
        .filter_map(|row| Handle::new(row.id).ok())
        .find(|handle| ignite_daemon::verbproc::alive(home, handle));
    if let Some(handle) = running {
        return Some(Joined::Running(handle));
    }
    let waited_since = std::fs::read_to_string(home.join(WAITING)).ok()?;
    let waited_since = Timestamp::parse(waited_since.trim()).ok()?;
    let last = handles::ended(&conn, "land", 1).ok()?.pop()?;
    let finished = Timestamp::parse(last.finished_at.as_deref()?).ok()?;
    (last.exit == Some(0) && finished >= waited_since)
        .then(|| Handle::new(last.id).ok())
        .flatten()
        .map(Joined::Landed)
}

/// Kept while `ignite land` waits, so that the next one can tell whether this one was killed.
pub struct Waiting(PathBuf);

impl Waiting {
    pub fn begin(home: &Path) -> Waiting {
        let file = home.join(WAITING);
        if let Err(error) = std::fs::write(&file, SystemClock.now().to_string()) {
            eprintln!("ignite: {}: {error}", file.display());
        }
        Waiting(file)
    }

    /// The command has the landing's result.
    pub fn answered(self) {
        let _ = std::fs::remove_file(self.0);
    }
}

#[cfg(test)]
#[path = "cloud_landing_tests.rs"]
mod tests;
