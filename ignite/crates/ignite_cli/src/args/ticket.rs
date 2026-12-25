//! Arguments for ticket creation, editing and queries.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::values::{Allocation, parse_allocation, parse_every, parse_priority, parse_saving};

/// Fields shared by `ticket create` and `ticket update`.
#[derive(Debug, Args)]
pub struct TicketFieldArgs {
    /// P0 (highest) to P4.
    #[arg(short = 'p', long, value_parser = parse_priority)]
    pub priority: Option<u8>,
    /// task, epic, bug, feature, chore, decision, spike, story, milestone or meta (a scheduled
    /// ticket; see `--every`).
    #[arg(long = "type")]
    pub ticket_type: Option<String>,
    #[arg(long)]
    pub parent: Option<String>,
    /// Read the body from a file.
    #[arg(long)]
    pub body_file: Option<PathBuf>,
    #[arg(long)]
    pub acceptance: Option<String>,
    /// Read the notes from a file, replacing any the ticket has. Notes are for what later
    /// readers of the ticket should know that the body does not say. A meta-ticket's notes
    /// are given to each copy when it is filed, so a copy can leave notes for the copies
    /// after it by writing them on the meta-ticket.
    #[arg(long)]
    pub notes_file: Option<PathBuf>,
    /// Read the design from a file, replacing any the ticket has. An epic's design holds the
    /// sections its children's `design:<id>` labels name.
    #[arg(long)]
    pub design_file: Option<PathBuf>,
    /// An epic's worker share or a ticket's queue weight. Zero parks work. `none` clears it, so
    /// the parent's, the pool's or the epic queue's applies.
    #[arg(long, alias = "workers", value_parser = parse_allocation)]
    pub allocation: Option<Allocation>,
    /// A hard cap on an epic's workers.
    #[arg(long)]
    pub max_workers: Option<u32>,
    /// The cores the ticket is expected to use.
    #[arg(long)]
    pub cores: Option<f64>,
    /// The operating system the work requires. Use `any` to clear the requirement.
    #[arg(long, value_parser = ["macos", "windows", "any"])]
    pub needs_os: Option<String>,
    /// Estimated agent minutes for this ticket's own work. Use 0 to clear it.
    #[arg(long)]
    pub estimate_minutes: Option<u32>,
    /// Estimated agent minutes for work that has yet to be filed. Use 0 to clear it.
    #[arg(long)]
    pub unfiled_minutes: Option<u32>,
    /// Make it a meta-ticket, a template the hub copies into a new child ticket on this
    /// schedule: hours (`6` or `6h`) or days (`2d`). A copy is filed when the meta-ticket is
    /// created and then at each due time, never while an earlier copy is still open. On create
    /// it implies `--type meta`, whose ID starts with `M`.
    #[arg(long, value_parser = parse_every)]
    pub every: Option<u32>,
    /// On create, your estimate of what the ticket would save a week, as `<unit>:<amount>` with
    /// a unit of `dollars`, `agent-hours` or `core-hours`, such as `agent-hours:12`. It makes
    /// the ticket an improvement, which takes the improvement share of hand-offs ahead of the
    /// epics' order, so the body must show the measurement the estimate comes from.
    #[arg(long, value_parser = parse_saving)]
    pub saving: Option<(f64, String)>,
}

#[derive(Debug, Subcommand)]
pub enum TicketCommand {
    /// File a ticket.
    Create {
        title: String,
        #[command(flatten)]
        fields: TicketFieldArgs,
        /// Comma-separated labels. Use `machine:<name>` and `provider:<name>` to pin work.
        #[arg(long, value_delimiter = ',')]
        labels: Vec<String>,
        /// Comma-separated tickets the new one depends on. The hub also adds a dependency on each
        /// unlanded ticket you hold under the same parent; see `--independent`.
        #[arg(long, value_delimiter = ',')]
        deps: Vec<String>,
        /// A follow-up that does not need your own unlanded change. Without it the hub makes the
        /// new ticket depend on every ticket you hold in progress, unlanded, under the same
        /// parent (or as its parent), so the pool does not hand it out before that change lands.
        #[arg(long)]
        independent: bool,
        /// In a cloud review, make your held review wait for this new ticket in the same epic.
        /// Use --independent if the default dependency on your unlanded review would form a cycle.
        #[arg(long)]
        block_held_review: bool,
        /// File it released for implementation even if it is an epic or under a pending one.
        /// Without this flag an epic, and a ticket under a pending epic, are filed
        /// `pending_approval` and the pool is never offered them until a person releases them;
        /// any other ticket is filed `open`.
        #[arg(long, conflicts_with = "pending")]
        release: bool,
        /// File it `pending_approval` even if it is a single ticket under no epic, so that the
        /// pool is never offered it until a person or an agent reviewing it releases it.
        #[arg(long)]
        pending: bool,
        /// File from a program such as a check or script. Adds a `machine:<name>` label for
        /// the machine running this command if the ticket has no machine pin.
        #[arg(long)]
        automatic: bool,
        /// File it even if no declared machine or the cloud could ever take it, such as a ticket
        /// meant to wait for a machine that does not exist yet. The hub notes it in the fleet
        /// change log. Without it the hub refuses such a ticket and says why.
        #[arg(long)]
        allow_unplaceable: bool,
        /// An image file to attach once the ticket is filed (repeatable). The text can show it
        /// with `![caption](attachment:<file name>)`.
        #[arg(long)]
        attach: Vec<PathBuf>,
    },
    /// Attach images to a ticket: files, an image pasted into this Claude Code session
    /// (`--pasted`) or the clipboard. Adds a comment showing them unless `--no-comment`.
    Attach(crate::ticket::attach::AttachArgs),
    /// Download or list a ticket's attachments.
    Attachment {
        #[command(subcommand)]
        command: crate::ticket::attach::AttachmentCommand,
    },
    /// A maintenance round's work with its playbook, on a fleet machine or in a cloud session:
    /// read what the round reviews, or merge the round's own notes into the playbook's.
    Maintenance {
        #[command(subcommand)]
        command: MaintenanceCommand,
    },
    /// Show one or more tickets.
    Show {
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long)]
        comments: bool,
        #[arg(long)]
        history: bool,
    },
    /// List tickets.
    List {
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        ancestor: Option<String>,
        #[arg(long)]
        label: Vec<String>,
        #[arg(long)]
        limit: Option<u32>,
        /// Include closed tickets.
        #[arg(long)]
        all: bool,
    },
    /// List ready tickets.
    Ready {
        #[arg(long)]
        ancestor: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        /// One line per ticket.
        #[arg(long)]
        brief: bool,
    },
    /// Change a ticket.
    Update {
        id: String,
        #[command(flatten)]
        fields: TicketFieldArgs,
        /// End `--allocation` at this RFC 3339 time, or when this ticket is claimed or closed.
        /// The hub then puts the earlier allocation back. A later edit of the allocation
        /// cancels that.
        #[arg(long, value_name = "TIME|TICKET", requires = "allocation")]
        until: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        assignee: Option<String>,
        #[arg(long)]
        add_label: Vec<String>,
        #[arg(long)]
        remove_label: Vec<String>,
        /// Release the ticket, and every descendant still pending approval, for
        /// implementation: each becomes `open`, so the pool may be offered it.
        #[arg(long, conflicts_with = "status")]
        release: bool,
        /// Save the change even if no declared machine or the cloud could ever take it, such as a ticket
        /// meant to wait for a machine that does not exist yet. The hub notes it in the fleet
        /// change log. Without it the hub refuses such a ticket and says why.
        #[arg(long)]
        allow_unplaceable: bool,
    },
    /// Close a ticket.
    Close {
        id: String,
        #[arg(long)]
        reason: String,
    },
    /// Reopen a closed ticket.
    Reopen { id: String },
    /// Defer a ticket until a time.
    Defer {
        id: String,
        /// An RFC 3339 time, such as 2026-11-20T09:00:00Z.
        #[arg(long)]
        until: String,
    },
    /// Clear a ticket's deferral.
    Undefer { id: String },
    /// Comment on a ticket.
    Comment {
        id: String,
        /// The comment text.
        #[arg(required_unless_present = "message", conflicts_with = "message")]
        text: Option<String>,
        /// The comment text, as `git commit -m` takes it.
        #[arg(short = 'm', long)]
        message: Option<String>,
    },
    /// Show a ticket's comments.
    Comments { id: String },
    /// Add, remove or list dependencies.
    Dep {
        #[command(subcommand)]
        command: DepCommand,
    },
    /// Change which ticket holds a failing check's regression.
    Regression {
        #[command(subcommand)]
        command: RegressionCommand,
    },
    /// Block until a ticket reaches a status. Exits 5 when the wait runs out.
    Wait {
        id: String,
        #[arg(long)]
        status: String,
        /// Seconds to wait before giving up.
        #[arg(long, default_value_t = 540)]
        timeout: u32,
    },
    /// List a ticket's children, closed ones included.
    Children {
        id: String,
        /// Only the children that are not closed, each with its assignee, what it waits on and
        /// the first line of its last comment.
        #[arg(long)]
        open: bool,
    },
    /// Find the tickets whose title, body or ID holds every word given, in any order and case.
    /// Those that match in the title come first. A cloud session gets at most 20.
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    /// Print the dependency graph.
    Graph {
        /// Include closed tickets.
        #[arg(long)]
        all: bool,
    },
    /// Take a ticket, as the acting session.
    Claim { id: String },
    /// Print every ticket, with its edges, comments and history, as JSON lines.
    Export {
        /// Only the tickets under this one, closed ones included, without the ticket itself.
        #[arg(long)]
        ancestor: Option<String>,
    },
    /// Apply a JSON batch file in one request that succeeds or fails as a whole.
    Batch { file: PathBuf },
}

#[derive(Debug, Subcommand)]
pub enum DepCommand {
    /// `id` depends on `on`.
    Add {
        id: String,
        on: String,
        #[arg(long)]
        kind: Option<String>,
        /// Allow `on` to lie outside `id`'s outermost epic. Use only when the user has approved
        /// this edge: the epic's workers do not reach `on`, so the epic can stall on it.
        #[arg(long)]
        external: bool,
    },
    Remove {
        id: String,
        on: String,
    },
    /// What `id` waits on and what waits on it, with each one's status and title.
    #[command(visible_alias = "ls")]
    List {
        id: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum RegressionCommand {
    /// Move `check` off the regression ticket the hub grouped it on and onto `ticket`, so that
    /// its later failures reopen `ticket` and not the old one.
    Move { check: String, ticket: String },
    /// Explicitly retire a deleted check's regression after a successful authoritative listing
    /// at the latest verified tip confirmed its removal.
    Retire {
        check: String,
        /// Why the check was intentionally removed.
        #[arg(short = 'm', long = "message")]
        note: String,
    },
}

/// `ignite ticket maintenance`.
#[derive(Debug, Subcommand)]
pub enum MaintenanceCommand {
    /// The round's theme, its playbook's body and notes, the tickets in progress and the paths
    /// they name, and the bug reports filed or closed since the notes' cursor. Records the theme
    /// and the notes read, against which `apply` tells this round's changes from another's.
    Context { round: String },
    /// Merges the round's notes (a `Round:` line, any `... reviewed through:` lines and its
    /// theme's `Candidates:`) into the playbook's notes, keeping other rounds' themes.
    Apply { round: String },
}
