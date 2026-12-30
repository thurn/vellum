//! The `[cards]` table of `ignite.toml`: which files the dashboard's Cards page counts,
//! and which tickets say that a set of cards is complete.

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
    /// How many cards there are to implement; unset, the page names no goal.
    #[serde(default)]
    pub goal: Option<Goal>,
    /// A sentence under the page's title that says what the count leaves out.
    #[serde(default)]
    pub note: String,
    /// How the page finds the sets that are complete; unset, it lists none.
    #[serde(default)]
    pub sets: Option<Sets>,
}

/// How the Cards page learns which sets are complete. Each set has one epic per bar, titled
/// `<set>, <bar>`, and has met the bar once that epic is closed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sets {
    /// The label that every such epic carries.
    pub label: String,
    /// The bars, in the order the page lists them.
    pub bars: Vec<Bar>,
}

/// One standard of completeness that a set can meet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bar {
    /// The bar's name as the epics' titles end with it, such as `playable`.
    pub name: String,
    /// The heading over the sets that have met the bar.
    pub heading: String,
    /// A sentence that says what meeting the bar means.
    #[serde(default)]
    pub note: String,
}

/// How the Cards page learns how many cards there are to implement. The number changes when new
/// cards are released, not when `staging` moves, so the hub asks again on a schedule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    /// Run from the repository's root with `{tip}` replaced by the commit at `staging`'s tip.
    /// It prints `{"count": <cards>, "outside": <cards>}`: the cards in the goal, and the
    /// implemented cards that the page counts although the goal leaves them out.
    pub command: Vec<String>,
    /// The hours between two runs. A run that fails is tried again after an hour at most.
    pub every_hours: u32,
    /// A sentence that says which cards the goal counts.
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
