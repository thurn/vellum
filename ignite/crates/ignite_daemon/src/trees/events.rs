//! Records build-directory changes in the daemon outbox before the next build can start.

use std::sync::Arc;

use ignite_core::ids::{Commit, MachineId, SessionId, TicketId, TreeId};
use ignite_core::protocol::hub::Record;
use ignite_core::protocol::{Class, Outcome, Usage};
use ignite_core::traits::{BuildResult, Hub};

use super::{Locked, Trees};

/// The build reason of a prebuild's record ([`Trees::record_prebuild`]).
pub const PREBUILD_REASON: &str = "prebuild";

pub(super) struct Source {
    machine: MachineId,
    ignite: String,
    cloud: Option<Arc<dyn Hub>>,
}

impl Trees {
    pub(crate) fn with_tree_records(
        mut self,
        machine: MachineId,
        ignite: String,
        cloud: Option<Arc<dyn Hub>>,
    ) -> Self {
        std::sync::Arc::get_mut(&mut self.inner)
            .expect("tree records configured before sharing the trees")
            .events = Some(Source {
            machine,
            ignite,
            cloud,
        });
        self
    }

    pub(super) fn record_tree_event(
        &self,
        locked: &Locked,
        tree: &TreeId,
        verb: &str,
        family: Option<String>,
        bytes_freed: Option<u64>,
        commit: Option<&Commit>,
    ) {
        let Some(source) = &self.inner.events else {
            return;
        };
        let mut record = self.event(source, tree, verb, family);
        record.bytes_freed = bytes_freed;
        record.commit = commit.cloned();
        Self::send(locked, source, &record);
    }

    /// Records what a prebuild of `product` in `tree` cost: verb `build`, the product as its
    /// family and build reason [`PREBUILD_REASON`], under the ticket and session the tree is
    /// leased to. A build that found the product current ran nothing and is not recorded.
    ///
    /// Before this record, a prebuild's builds reached no record at all (a check that joined
    /// one reports it as current), so the share of prebuilt products that no check went on to
    /// use could only be estimated.
    pub(super) fn record_prebuild(
        &self,
        tree: &TreeId,
        product: &str,
        result: &BuildResult,
        class: Class,
    ) {
        let Some(source) = &self.inner.events else {
            return;
        };
        let (usage, outcome): (&Usage, _) = match result {
            BuildResult::Current => return,
            BuildResult::Built { usage, .. } => (usage, None),
            BuildResult::Failed { usage, .. } => (usage, Some(Outcome::Fail)),
        };
        let mut record = self.event(source, tree, "build", Some(product.to_owned()));
        if let Ok(row) = self.row(tree) {
            record.ticket = row.ticket.and_then(|t| TicketId::new(t).ok());
            record.session = row.session.and_then(|s| SessionId::new(s).ok());
        }
        record.class = class;
        record.queued_s = usage.queued_s;
        record.wall_s = usage.wall_s;
        record.cpu_s = usage.cpu_s;
        record.instructions = usage.instructions.map(|n| n as f64);
        record.peak_mb = usage.peak_mb;
        record.outcome = outcome;
        record.build_reason = Some(PREBUILD_REASON.to_owned());
        Self::send(&self.lock(), source, &record);
    }

    /// A record of `verb` in `tree` with no cost, no outcome and no owner.
    fn event(&self, source: &Source, tree: &TreeId, verb: &str, family: Option<String>) -> Record {
        Record {
            machine: source.machine.clone(),
            ticket: None,
            session: None,
            tree: Some(tree.clone()),
            verb: verb.to_owned(),
            class: Class::Idle,
            family,
            queued_s: 0.0,
            wall_s: 0.0,
            cpu_s: 0.0,
            instructions: None,
            peak_mb: 0,
            outcome: None,
            commit: None,
            ignite: source.ignite.clone(),
            at: self.inner.clock.now(),
            bytes_freed: None,
            operation_id: None,
            build_reason: None,
            build_for: None,
            base: None,
            disk: None,
            waiting_for: None,
            refusal: None,
            compile_units: Vec::new(),
        }
    }

    fn send(locked: &Locked, source: &Source, record: &Record) {
        let (verb, tree, at) = (&record.verb, record.tree.as_ref(), record.at);
        // The outbox of a cloud session's daemon sends to a distant hub.
        if source
            .cloud
            .as_ref()
            .filter(|hub| !hub.is_distant())
            .is_some_and(|hub| hub.records(std::slice::from_ref(record)).is_ok())
        {
            return;
        }
        if let Err(error) = crate::outbox::push_record(&locked.db, record, at) {
            let tree = tree.map_or_else(String::new, ToString::to_string);
            eprintln!("ignite: could not queue {verb} record for {tree}: {error}");
        }
    }

    /// Records a refresh of `tree`'s build pack that found `blocker` using the build directories:
    /// verb `pack-refresh`, family `waited` or `skipped`, with the blocker and whether a pack was
    /// applied in `waiting_for`. A wait's own record has the seconds, but not what came of it.
    pub(super) fn record_pack_refresh(
        &self,
        tree: &TreeId,
        blocker: &str,
        waited: bool,
        outcome: &super::PackOutcome,
    ) {
        let Some(source) = &self.inner.events else {
            return;
        };
        let family = if waited { "waited" } else { "skipped" };
        let mut record = self.event(source, tree, "pack-refresh", Some(family.to_owned()));
        if let Ok(row) = self.row(tree) {
            record.ticket = row.ticket.and_then(|t| TicketId::new(t).ok());
            record.session = row.session.and_then(|s| SessionId::new(s).ok());
        }
        record.waiting_for = Some(format!("{blocker}; {}", outcome.applied()));
        Self::send(&self.lock(), source, &record);
    }

    pub(super) fn record_seed(&self, tree: &TreeId, kind: &str, commit: &Commit) {
        self.record_tree_event(
            &self.lock(),
            tree,
            "seed",
            Some(kind.to_owned()),
            None,
            Some(commit),
        );
    }
}
