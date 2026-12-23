//! The `[cards]` table of `ignite.toml`: which files the dashboard's Cards page counts.

use serde::{Deserialize, Serialize};

/// What the Cards page counts. Unset, the page says that nothing is configured.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cards {
    /// Git pathspecs that each match one file per implemented card. Include a directory's
    /// earlier paths, so that a commit that moved it is not counted as adding every card.
    #[serde(default)]
    pub files: Vec<String>,
    /// The implemented cards that have no file; unset, there are none.
    #[serde(default)]
    pub fileless: Option<Fileless>,
    /// A sentence under the page's title that says what the count leaves out.
    #[serde(default)]
    pub note: String,
}

/// How the Cards page learns how many implemented cards have no file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fileless {
    /// Run from the repository's root with `{tip}` replaced by a commit. It prints a JSON array
    /// of `{"at": <UTC time>, "count": <cards>}`, oldest first: from `at` until the next entry
    /// there were that many such cards, and the first entry stands for every earlier moment.
    pub command: Vec<String>,
    /// Git pathspecs of the files the answer depends on. The hub runs the command again only
    /// when `staging` has changed one of them.
    pub inputs: Vec<String>,
}
