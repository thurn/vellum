//! Every verb and flag of the `ignite` command.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::fleet::FleetCommand;
pub use crate::queue::QueueCommand;
pub use pool::PoolCommand;
pub use ticket::{
    DepCommand, MaintenanceCommand, RegressionCommand, TicketCommand, TicketFieldArgs,
};

/// Builds, checks and delivery for agents. Run `ignite prime` for the whole workflow.
#[derive(Debug, Parser)]
#[command(name = "ignite", version)]
pub struct Cli {
    /// Print the result as one JSON object.
    #[arg(long, global = true)]
    pub json: bool,
    /// Return immediately for a run, test, check, land or wait.
    #[arg(long)]
    pub detach: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Claim a ticket (or file one from a quoted summary), lease a build tree at the tip and
    /// print the ticket.
    Start {
        /// A ticket ID, or a summary for a new ticket.
        ticket: String,
        /// The code of the reservation a hand-off made for this session.
        #[arg(long)]
        reservation: Option<String>,
        /// In a cloud session: the one-time code from the session's prompt, traded for the
        /// session's tokens.
        #[arg(long, requires = "cloud_hub")]
        cloud_code: Option<String>,
        /// In a cloud session: the address of the hub's cloud listener, from the prompt.
        #[arg(long, requires = "cloud_code")]
        cloud_hub: Option<String>,
    },
    /// Print the ticket's brief again.
    Brief,
    /// Run the named checks in this tree.
    Test {
        #[arg(required = true)]
        names: Vec<String>,
        /// Run again even where the result cache has an answer.
        #[arg(long)]
        rerun: bool,
        /// Run every check the names select, even past a family's `test_limit` or
        /// `test_limit_cpu_minutes`.
        #[arg(long)]
        all: bool,
        /// Match substrings in other families even when a name is a whole family name.
        #[arg(long)]
        all_matches: bool,
        /// Match each name literally as a whole check name, not as a substring or glob.
        #[arg(long)]
        exact: bool,
    },
    /// Run what the landing gate would run on the tree as it is.
    Check {
        /// Print which checks the gate would choose, and why, without running them.
        #[arg(long)]
        plan: bool,
        /// Leave the working tree unchanged instead of formatting touched files.
        #[arg(long)]
        no_format: bool,
        #[arg(long)]
        rerun: bool,
    },
    /// Rebase the tree's branch onto the tip. With `[land] keep_base_on_sync`, the base stays
    /// when no file the branch changes changed on the tip since it.
    Sync {
        /// Rebase onto the tip even when no file the branch changes changed there.
        #[arg(long)]
        rebase: bool,
    },
    /// Rebase, run the gate, land the commits, close the ticket and release the tree.
    Land {
        /// Run this gate in a landing checkout and stack one same-worker successor.
        #[arg(long = "async")]
        asynchronous: bool,
        /// Only check whether a change of the pinned compiler is safe to land: its rollout plan,
        /// the fleet's installed compilers and the candidate checks. Lands nothing.
        #[arg(long, conflicts_with = "asynchronous")]
        preflight: bool,
        /// The note dependent tickets will read; the landed commits' subjects when omitted.
        #[arg(short = 'm', long = "message")]
        note: Option<String>,
        /// Land even though the ticket holds regression checks the hub has switched off, which
        /// no gate runs. Only for justiciars: a worker moves such a check to its follow-up
        /// ticket with `ignite ticket regression move`.
        #[arg(long)]
        allow_off_checks: bool,
        /// Explicitly retire a deleted regression check held by this ticket once the landing's
        /// gate confirms it is absent from a successful authoritative listing of its family. A
        /// switched-off check stays off until a verified tip that contains the landing confirms
        /// the deletion with its own listing; if that tip still lists it, it reopens.
        #[arg(long = "retire-check")]
        retire_checks: Vec<String>,
    },
    /// Give the ticket back unfinished: save the tree's work on the remote and release
    /// the tree.
    Release {
        /// The ticket's exact state, for whoever starts it next.
        #[arg(short = 'm', long = "message")]
        note: Option<String>,
        /// What the ticket needs: `person` (which needs a note) sets it aside for a person, an
        /// operating system such as `windows` records the required system. A capability from
        /// `[capabilities]` such as `arena` adds `needs:arena`. A machine name sets
        /// the `machine:<name>` label, replacing any machine pin on the ticket. A system or
        /// capability that the ticket's machine pin cannot offer removes that pin, and a
        /// release that no machine could take even then is refused.
        #[arg(long)]
        needs: Option<String>,
        /// Return the landings freeze's recovery ticket to upkeep while its repaired tip verifies.
        #[arg(long, conflicts_with = "needs")]
        await_tip: bool,
        /// Keep the ticket from the pool until a time (RFC 3339, such as
        /// 2026-12-06T09:00:00Z), `freeze` until the landings freeze ends, a ticket ID until
        /// that ticket closes, or `sweep:<commit>` until a native sweep of a `master` holding
        /// that landed fix. Use it when you are told to pause, when another open ticket blocks
        /// the landing, or when a `native-repair` ticket's fix has landed but not reached
        /// `master`, so no other worker claims the ticket meanwhile.
        #[arg(
            long,
            value_name = "TIME|freeze|TICKET|sweep:COMMIT",
            conflicts_with = "await_tip"
        )]
        hold_until: Option<String>,
    },
    /// Close the ticket without landing anything, and release the tree.
    Close {
        /// Why it needs no landing: obsolete, already done, or no change to the repository.
        #[arg(short = 'm', long = "message")]
        reason: String,
        /// Close even though the ticket holds regression checks the hub has switched off. Only
        /// for justiciars, as for `ignite land`.
        #[arg(long)]
        allow_off_checks: bool,
        /// Close even though the tree holds commits the integration branch lacks, and delete
        /// them with the tree's saved branch.
        #[arg(long)]
        discard: bool,
        /// Close a tree whose commits the integration branch lacks by ID but already holds by
        /// content: Ignite checks that merging them changes no file, then deletes them.
        #[arg(long, conflicts_with = "discard")]
        landed: bool,
        /// Close a ticket whose landing a tip round reverted without applying its work again,
        /// saying why: the work is back in another form, or is no longer wanted. The reason is
        /// recorded on the ticket.
        #[arg(long, value_name = "WHY")]
        abandon_reverted: Option<String>,
        /// Close a ticket that owns the repair of a landing a release train excluded, naming a
        /// commit of the staging landing that already repaired it. That landing becomes the
        /// replacement, which the next train verifies against the original failing checks.
        #[arg(long, value_name = "COMMIT")]
        replaced_by: Option<String>,
    },
    /// Run any other heavy command with cores from the daemon, and record it.
    Run {
        #[arg(long, value_enum, default_value_t = ClassArg::Agent)]
        class: ClassArg,
        #[arg(long)]
        ticket: Option<String>,
        /// Cores wanted; the grant may be smaller.
        #[arg(long)]
        cores: Option<u32>,
        /// The command rereads the file `IGNITE_CORES_FILE` names while it runs, so its grant
        /// may grow as cores free up.
        #[arg(long)]
        grows: bool,
        /// How long the command may run, such as 8h. It is ended at this limit, and judged
        /// stuck only when it writes no new line to `IGNITE_PROGRESS_FILE` for 30 minutes.
        #[arg(long)]
        hang_limit: Option<String>,
        /// In a cloud session, a run whose hang limit is over two hours runs on a fleet machine,
        /// which sends back the files the command changed, added or deleted under each of these
        /// paths (relative to the checkout's root). Elsewhere the files are written in place.
        #[arg(long, value_name = "PATH")]
        keep: Vec<String>,
        /// The command, after `--`.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Block until a running operation finishes, or with `emergency` until the emergency ends.
    Wait { handle: String },
    /// End a running command of this session's, such as a landing before its push begins.
    Stop {
        handle: String,
        /// End a command of any session's, or a daemon's internal verb, and its verb process if
        /// it does not stop when asked. Only for incident commanders, justiciars and the operator.
        #[arg(long)]
        force: bool,
    },
    /// Create, show, list, link and comment on tickets.
    Ticket {
        #[command(subcommand)]
        command: Box<TicketCommand>,
    },
    /// In a cloud session, have a fleet machine run a command of `[pool.cloud.delegates]` and
    /// print its output, saving the files it names.
    Delegate {
        /// The delegate's name in `ignite.toml`.
        name: String,
        /// The verb and its arguments, passed to the delegate's program.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Upload or list the hub's public build artifacts.
    Artifact {
        #[command(subcommand)]
        command: crate::artifact::ArtifactCommand,
    },
    /// Show one or more tickets, like `ticket show`. For a check's record use `why`.
    Show {
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long)]
        comments: bool,
        #[arg(long)]
        history: bool,
    },
    /// List tickets, like `ticket list`. Closed tickets are left out unless `--all` is given.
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
        /// Accepted for habit: open tickets are what the list shows without `--all`.
        #[arg(long, conflicts_with = "all")]
        open: bool,
    },
    /// Comment on a ticket, like `ticket comment`. The text is an argument or `-m <text>`.
    Comment {
        id: String,
        /// The comment text.
        #[arg(required_unless_present = "message", conflicts_with = "message")]
        text: Option<String>,
        /// The comment text, as `git commit -m` takes it.
        #[arg(short = 'm', long)]
        message: Option<String>,
    },
    /// Print a check's record: its cost, its failures, where it runs and why.
    Why {
        check: String,
        /// List the inputs its hash covers.
        #[arg(long)]
        inputs: bool,
    },
    /// Print the machine's state.
    Status {
        /// Show the cores admitted and the tickets waiting for them.
        #[arg(long)]
        admission: bool,
        /// Show each exploration family's finds and share.
        #[arg(long)]
        exploration: bool,
    },
    /// Check the machine's health and say what to fix.
    Doctor,
    /// Print the whole workflow.
    Prime,
    /// List the guide topics, or print one: the rules for one situation.
    Guide {
        /// The topic, such as `review`.
        topic: Option<String>,
    },
    /// Build the executable, register the machine with the hub and start the daemon at login.
    Install,
    /// View or edit the fleet's machine and provider settings.
    Fleet {
        #[command(subcommand)]
        command: Option<FleetCommand>,
    },
    /// Order epics in a queue, whose places the hub turns into weights, so that the later epics
    /// move up by themselves when the first one closes.
    Queue {
        #[command(subcommand)]
        command: QueueCommand,
    },
    /// Plan a reboot of this machine: it stops taking work an hour ahead, tells its sessions to
    /// wrap up 15 minutes ahead, stops the rest at the deadline with their work saved for other
    /// machines, and takes work again once it has rebooted. With no flag, show the plan.
    Shutdown(crate::shutdown::ShutdownArgs),
    /// Manage where this machine keeps its build trees.
    Trees {
        #[command(subcommand)]
        command: TreesCommand,
    },
    /// The machine's pool of worker sessions.
    #[command(disable_help_subcommand = true)]
    Pool {
        #[command(subcommand)]
        command: PoolCommand,
    },
    /// Comment on a ticket and send the text to the session working it now:
    /// `ignite tell <ticket | session> "<text>"` or `ignite tell --all "<text>"`.
    Tell {
        /// Every ticket in progress, on every machine.
        #[arg(long)]
        all: bool,
        /// End the CLI worker's running turn and start the next one with the text, instead of
        /// waiting for the turn to end. Only for CLI workers.
        #[arg(long)]
        now: bool,
        /// The ticket or session, then the text; only the text with `--all`.
        #[arg(required = true, num_args = 1..=2)]
        words: Vec<String>,
    },
    /// Ask for a justiciar, for an emergency that stops work and no ordinary ticket fixes, or
    /// for a ticket that cannot be completed as written:
    /// `ignite justiciar [--here] "<what is broken, and the evidence>"`. While other justiciar
    /// tickets are open it lists them and files nothing until you add `--same` or `--new`.
    Justiciar {
        /// Only this machine can work it, such as for its disk or its tools.
        #[arg(long)]
        here: bool,
        /// Add the evidence to this open justiciar ticket, which is about the same fault.
        #[arg(long, value_name = "TICKET", conflicts_with = "new")]
        same: Option<String>,
        /// File a separate ticket: no open justiciar ticket is about this fault.
        #[arg(long)]
        new: bool,
        /// What is broken, and the evidence.
        #[arg(required = true)]
        reason: Vec<String>,
    },
    /// Pause new landings or all new heavy work across the fleet during an emergency.
    Emergency {
        #[command(subcommand)]
        command: Option<crate::emergency::EmergencyCommand>,
    },
    /// For the operator's `/rush` skill only: put this session's work ahead of every class but
    /// tip builds and emergencies until its ticket lands or is released.
    #[command(hide = true)]
    Rush {
        #[command(subcommand)]
        command: Option<RushCommand>,
    },
    /// Check an epic's ticket graph.
    Plan {
        #[command(subcommand)]
        command: PlanCommand,
    },
    /// The landing gate's values.
    Gate {
        #[command(subcommand)]
        command: GateCommand,
    },
    /// Print spending, ticket activity, repairs and accepted product changes per staffed
    /// fleet hour. Include the seven-day escape rate for fully observed promotions.
    Ledger {
        /// How many hours back to count.
        #[arg(long, default_value_t = 24.0)]
        hours: f64,
        /// Instead, list each landing a cloud session made: its gate's time split into
        /// building, testing and queueing for cores, its peak disk and memory, the build packs
        /// it took and the checks that failed only in the container, then the median gate. Then
        /// list why landings on any machine were refused and the families that refused most.
        #[arg(long)]
        cloud: bool,
    },
    /// Cut a candidate at the next poll, or retry a completed blocked pin.
    Candidate {
        /// The full staging commit to include in the urgent cut.
        #[arg(long)]
        urgent: String,
    },
    /// Show the release train, or relist a platform or recut the train when it is stuck.
    Train {
        #[command(subcommand)]
        command: crate::train::TrainCommand,
    },
    /// List flaky checks, or switch a check on or off by hand.
    Flaky {
        #[command(subcommand)]
        command: crate::flaky::FlakyCommand,
    },
    /// Measure the rebuild cost of a named edit.
    Rebuild {
        name: Option<String>,
        /// Count these comma-separated crate names with Cachegrind on Linux.
        #[arg(long, requires_all = ["name", "at"], conflicts_with_all = ["list","last"])]
        count_crates: Option<String>,
        /// Measure a locally available commit, without updating a branch.
        #[arg(long, requires = "count_crates")]
        at: Option<String>,
        /// List the named edits.
        #[arg(long)]
        list: bool,
        /// Print the stored counts instead of measuring.
        #[arg(long)]
        last: bool,
    },
    /// Rerun a sample of cache hits to check the cache.
    Audit {
        /// Run a sample now instead of in idle time.
        #[arg(long)]
        now: bool,
        /// Show confirmed sample results, backlog, and cloud usage.
        #[arg(long, conflicts_with_all = ["now", "nightly"])]
        status: bool,
        /// Run only the nightly allowance assigned to this ticket.
        #[arg(long, conflicts_with = "now")]
        nightly: Option<String>,
    },
    /// Check the check manifests against the checkout.
    Manifest {
        #[command(subcommand)]
        command: ManifestCommand,
    },
    /// Import the old systems' data into the hub's database. Safe to run twice.
    Import {
        /// The hub's database file, created if it does not exist.
        #[arg(long)]
        hub: PathBuf,
        /// The old ticket service's database file, which is only read.
        #[arg(long)]
        tickets: Option<PathBuf>,
        /// The folder of the old run log's `*.jsonl` files. Verdicts are read from the
        /// tickets, so import those first or in the same command.
        #[arg(long, alias = "runlog")]
        run_log: Option<PathBuf>,
        /// The old efficiency store, whose `compile_timings` table holds per-crate timings.
        #[arg(long)]
        compile_timings: Option<PathBuf>,
        /// An old lane whose checks are exploration, left out of the check records; repeatable.
        #[arg(long)]
        exploration: Vec<String>,
        /// Report what would be written, and write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Check once that the daemon answers; kick it, or go back to the last-good build, if not.
    Monitor,
    /// Run the daemon.
    #[command(hide = true)]
    Daemon,
    /// Serve the hub at `IGNITE_HUB_LISTEN` (and `IGNITE_HUB_PUBLIC_LISTEN`), as the hub's login
    /// service does on the hub's machine, or restore its tickets from this machine's mirror.
    Hub {
        #[command(subcommand)]
        command: Option<HubCommand>,
    },
    /// Run one command as its supervisor.
    #[command(hide = true)]
    Supervise { spec: PathBuf },
    /// Cargo's compiler wrapper.
    #[command(hide = true, name = "rustc-wrap")]
    RustcWrap(Passthrough),
    /// Cargo's test runner.
    #[command(hide = true)]
    Runner(Passthrough),
    /// What a pool worker's `Stop` hook reports at the end of a turn: `pass`, `block` with the
    /// text to keep the worker going, or `released`.
    #[command(hide = true, name = "turn-ended")]
    TurnEnded {
        #[arg(long)]
        session: String,
        /// The hook already kept the worker going once this turn.
        #[arg(long)]
        again: bool,
        /// The worker's last message, the release note when it stops again.
        #[arg(long)]
        note: Option<String>,
        /// The session's own process, the hook's parent: a turn that ends with a process still
        /// running under it is waiting, not stopping.
        #[arg(long)]
        parent: Option<u32>,
        /// The transcript ID of the process that stopped. A process that the worker started
        /// has another one than the worker, and its stop changes nothing.
        #[arg(long)]
        transcript: Option<String>,
    },
    /// Checks this executable on this machine, for the daemon that is about to restart into it.
    #[command(hide = true)]
    Internal {
        #[command(subcommand)]
        command: InternalCommand,
    },
}

/// The subcommands of `ignite hub`. Without one, it serves the hub.
#[derive(Debug, Subcommand)]
pub enum HubCommand {
    /// Send the hub its tickets as this machine's ticket mirror recorded them: as of `--at`,
    /// replacing later copies, or the newest of every ticket to seed a new hub.
    Restore {
        /// Restore from this machine's ticket mirror (`mirror.db` in the Ignite home), the only
        /// source there is.
        #[arg(long, required = true)]
        from_mirror: bool,
        /// Roll each ticket back to how it stood at this time, `YYYY-MM-DDTHH:MM:SSZ` in UTC.
        /// The mirror keeps one version of a ticket a day from over 14 days ago, so for a day that
        /// long ago give its end, `T23:59:59.999Z`.
        #[arg(long)]
        at: Option<String>,
        /// Roll back only the tickets this actor changed after `--at`.
        #[arg(long)]
        actor: Option<String>,
        /// Say what would be sent, and send nothing.
        #[arg(long)]
        dry_run: bool,
    },
}

/// The subcommands of `ignite internal`, which Ignite runs on itself.
#[derive(Debug, Subcommand)]
pub enum InternalCommand {
    /// Run a delegated command through the local daemon and follow its handle to completion.
    FleetRun {
        /// Arguments for the local `ignite run`, after `--`.
        #[arg(last = true, required = true)]
        args: Vec<String>,
    },
    /// Run a command, copying the last line of the file `IGNITE_PROGRESS_FILE` names into
    /// `file` while it runs, so a fleet machine running a cloud session's long `ignite run` can
    /// send its progress to the session.
    RelayProgress {
        file: std::path::PathBuf,
        /// The command, after `--`.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Parse `ignite.toml` and the check manifests and migrate a copy of `daemon.db`, as a
    /// daemon starting now would; exit 0 if all of it works.
    Selftest,
    /// Run the verb of a running handle in this process, from start to finish (a verb process),
    /// and write its reply into the handle's row.
    Verb {
        handle: String,
        /// Assemble the saved cloud session's gate.
        #[arg(long)]
        cloud: bool,
    },
    /// Start the daemon of this container's cloud session apart from the command that needs it,
    /// and return once it listens.
    CloudDaemon {
        /// Be that daemon, until it has answered every request.
        #[arg(long)]
        serve: bool,
    },
    /// Take the turn lock of the CLI session `IGNITE_CLI_TURN` names, then become the CLI
    /// program given after `--`: one turn of a worker in CLI mode, run by its supervisor.
    CliTurn {
        /// The Ignite home, which holds the session's turn lock.
        #[arg(long)]
        home: std::path::PathBuf,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
        command: Vec<String>,
    },
    /// Make the running daemon restart into its own executable, as it does into a new release,
    /// and wait until the new daemon answers. A drill: refused to a session that holds a tree.
    Restart,
    /// Run one headless justiciar turn for `ignite monitor`: hold `lock` while `command` runs,
    /// with its output in `log`.
    JusticiarTurn {
        lock: std::path::PathBuf,
        log: std::path::PathBuf,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
        command: Vec<String>,
    },
    /// Probe one trees root for `ignite monitor`: hold `lock` while reading `root`'s metadata.
    ProbeStorage {
        lock: std::path::PathBuf,
        root: std::path::PathBuf,
    },
}

/// Arguments passed through untouched.
#[derive(Debug, Args)]
pub struct Passthrough {
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ClassArg {
    Land,
    Agent,
    Tip,
    Batch,
    Idle,
}

#[derive(Debug, Subcommand)]
pub enum ManifestCommand {
    /// Print every input pattern that matches no tracked file and every `crate:` that names
    /// no workspace package; exit 1 if there is any.
    Lint,
}

#[derive(Debug, Subcommand)]
pub enum PlanCommand {
    /// Report the epic's graph and fail on blocking dependencies outside the plan.
    Check { epic: String },
}

#[derive(Debug, Subcommand)]
pub enum GateCommand {
    /// Recompute the gate's threshold from the last days of history. Changes nothing.
    Replay {
        #[arg(long, default_value_t = 14)]
        days: u32,
        /// The hub's database file, which holds the check records, results, regressions and
        /// landings. It is opened read-only.
        #[arg(long, required_unless_present_any=["quality_floor","replace"])]
        hub: Option<PathBuf>,
        /// Replay confirmed product defects under the proposed manifest placements.
        #[arg(long, conflicts_with = "replace")]
        quality_floor: bool,
        /// List defects that would lose a check if this check were removed.
        #[arg(long, requires = "with")]
        replace: Option<String>,
        /// A faster check that must have independently detected every such defect.
        #[arg(long, requires = "replace")]
        with: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum TreesCommand {
    /// Delete one tree's build output to free its build slot, for incident commanders,
    /// justiciars and the operator. The lease stays with its holder, whose ticket is told.
    Evict {
        /// The tree, such as `tree-05`.
        tree: String,
        /// Stop the commands running in the tree first, instead of refusing.
        #[arg(long)]
        force: bool,
    },
    /// Provision an APFS volume with matching reserve and quota.
    Volume {
        /// Use the volume for Ignite's databases and services instead of build trees.
        #[arg(long)]
        state: bool,
        /// Reserve and quota in decimal gigabytes.
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        size_gb: u32,
    },
}

impl Command {
    /// The verb's name, as the client sends it to the daemon.
    pub fn verb(&self) -> &'static str {
        match self {
            Command::Start { .. } => "start",
            Command::Brief => "brief",
            Command::Close { .. } => "close",
            Command::Test { .. } => "test",
            Command::Check { .. } => "check",
            Command::Sync { .. } => "sync",
            Command::Land { .. } => "land",
            Command::Release { .. } => "release",
            Command::Run { .. } => "run",
            Command::Wait { .. } => "wait",
            Command::Stop { .. } => "stop",
            // Answered by the same code as `ticket show`.
            Command::Ticket { .. }
            | Command::Show { .. }
            | Command::List { .. }
            | Command::Comment { .. } => "ticket",
            Command::Artifact { .. } => "artifact",
            Command::Delegate { .. } => "delegate",
            Command::Why { .. } => "why",
            Command::Status { .. } => "status",
            Command::Doctor => "doctor",
            Command::Prime => "prime",
            Command::Guide { .. } => "guide",
            Command::Install => "install",
            Command::Fleet { .. } => "fleet",
            Command::Queue { .. } => "queue",
            Command::Shutdown(_) => "shutdown",
            Command::Trees { .. } => "trees",
            Command::Pool { .. } => "pool",
            Command::Tell { .. } => "tell",
            Command::Justiciar { .. } => "justiciar",
            Command::Emergency { .. } => "emergency",
            Command::Rush { .. } => "rush",
            Command::Plan { .. } => "plan",
            Command::Gate { .. } => "gate",
            Command::Candidate { .. } => "candidate",
            Command::Train { .. } => "train",
            Command::Flaky { .. } => "flaky",
            Command::Ledger { .. } => "ledger",
            Command::Rebuild { .. } => "rebuild",
            Command::Audit { .. } => "audit",
            Command::Manifest { .. } => "manifest",
            Command::Import { .. } => "import",
            Command::Monitor => "monitor",
            Command::Daemon => "daemon",
            Command::Hub { .. } => "hub",
            Command::Supervise { .. } => "supervise",
            Command::RustcWrap(_) => "rustc-wrap",
            Command::Runner(_) => "runner",
            Command::Internal { .. } => "internal",
            Command::TurnEnded { .. } => "turn-ended",
        }
    }
}

/// The subcommands of `ignite rush`, which the daemon's `rush` verb answers (see
/// `ignite_daemon::rush`).
#[derive(Debug, Subcommand)]
pub enum RushCommand {
    /// End this session's rush before its ticket lands.
    End,
}

mod pool;
#[cfg(test)]
mod tests;
mod ticket;
