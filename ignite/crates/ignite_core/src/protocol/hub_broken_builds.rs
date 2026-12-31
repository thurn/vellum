//! `POST /broken-builds`, and `POST /cloud/v1/broken-builds` for a cloud session: a landing found
//! that a build fails at `staging` itself.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::ids::{CheckName, Commit, TicketId};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokenBuildReport {
    /// The ticket whose landing found it.
    pub ticket: TicketId,
    /// The check whose build fails.
    pub check: CheckName,
    /// The `staging` commit it fails on.
    pub commit: Commit,
    /// The compiler errors of that build. Never empty.
    pub errors: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokenBuildFiled {
    /// The ticket that holds the repair.
    pub ticket: TicketId,
}
