//! The `[cards]` table of `ignite.toml`: which files the dashboard's Cards page counts.

use serde::{Deserialize, Serialize};

/// What the Cards page counts. Unset, the page says that nothing is configured.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cards {
    /// Git pathspecs that each match one file per implemented card. Include a directory's
    /// earlier paths, so that a commit that moved it is not counted as adding every card.
    #[serde(default)]
    pub files: Vec<String>,
    /// A sentence under the page's title that says what the count leaves out.
    #[serde(default)]
    pub note: String,
}
