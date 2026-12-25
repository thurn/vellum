//! How a cloud session's landing publishes the commit that the hub protects from rebase conflicts
//! (see `crate::land::protection`).
//!
//! A container may push no ref but a branch, so it sends the commit to the hub as a git bundle, as
//! it does with saved work, and the hub's machine pushes it to the ticket's protected ref. Until
//! December 25, 2026 cloud landings were not protected at all. In the 24 hours to 6:35 AM Pacific
//! that day, 53 tickets that needed over an hour to land had lost at least two landings to
//! conflicts. The third and later conflicts of cloud tickets cost 12 hours between landings and 13
//! in them.
//!
//! The hub deletes the ref when the session says that the landing ended, or when the ticket lands,
//! which ends the session's token.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::cloud::BundleStored;
use ignite_core::traits::{Error, Result};

use crate::cloud_hub::{BUNDLE_TRIES, CloudHub, Sent};

/// Sends the commits of protected landings to the hub.
pub struct Publisher {
    pub hub: Arc<CloudHub>,
    /// The remote-tracking ref of the integration branch, whose commits a bundle leaves out.
    pub base: String,
    /// The folder a bundle is written to while it is sent.
    pub scratch: PathBuf,
}

impl Publisher {
    /// Has the hub push `commit`, of the repository at `path`, to the protected ref of `ticket`.
    pub fn publish(&self, path: &Path, ticket: &TicketId, commit: &Commit) -> Result<()> {
        std::fs::create_dir_all(&self.scratch)?;
        let name = format!("ignite-{ticket}-{}-protected", std::process::id());
        let file = self.scratch.join(format!("{name}.bundle"));
        let sent = ignite_git::save::bundle_commit(path, commit, &name, &self.base, &file)
            .and_then(|written| {
                if written {
                    self.hub.send_protected(&std::fs::read(&file)?)?;
                }
                Ok(())
            });
        let _ = std::fs::remove_file(&file);
        sent
    }
}

impl CloudHub {
    /// Sends the commit of the ticket's protected landing as a git bundle
    /// (`PUT /cloud/v1/protected-commit`).
    pub fn send_protected(&self, bundle: &[u8]) -> Result<BundleStored> {
        let (method, path) = ("PUT", "/protected-commit");
        let body = Some(("application/octet-stream", bundle));
        self.send_retrying(method, path, body, BUNDLE_TRIES, Sent::retryable)
            .decode(method, path)
    }
}

/// The error of a landing that has no [`Publisher`].
pub(crate) fn unpublished() -> Error {
    Error::Invalid("this session cannot publish a protected commit".to_owned())
}
