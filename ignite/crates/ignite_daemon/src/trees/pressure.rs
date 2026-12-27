//! Report build slots, output availability and build directory sizes to the hub.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use ignite_core::capacity::BYTES_PER_GIB;
use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::TicketId;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::{Kind, Trees, choice, volume_space};

/// Returns true when build cores are queued or saturated so speculative prebuilds should be
/// skipped. Idle prebuilds also yield whenever any Ignite command holds a core or outside load
/// takes at least half the machine.
pub(crate) fn scheduler_prebuild_pressure(
    scheduler: Arc<crate::sched::Scheduler>,
) -> Arc<dyn Fn(Class) -> bool + Send + Sync> {
    Arc::new(move |class| {
        let status = scheduler.status();
        let queued = status.classes.iter().any(|entry| entry.waiting > 0);
        if queued || status.memory_pressed {
            return true;
        }
        match class {
            Class::Idle => status.granted > 0 || status.outside * 2 >= status.cores,
            _ => status.committed >= status.cores,
        }
    })
}

impl Trees {
    pub(crate) fn with_prebuild_pressure(
        mut self,
        check: Arc<dyn Fn(Class) -> bool + Send + Sync>,
    ) -> Self {
        Arc::get_mut(&mut self.inner)
            .expect("prebuild pressure configured before sharing the trees")
            .prebuild_pressured = Some(check);
        self
    }

    pub(super) fn prebuild_pressured(&self, class: Class) -> bool {
        self.inner
            .prebuild_pressured
            .as_ref()
            .is_some_and(|check| check(class))
    }

    pub(crate) fn dispatch_pressure(
        &self,
        queue_seconds: u32,
        recovery_seconds: u32,
        cpu_percent: Option<u32>,
    ) -> DispatchPressure {
        let outputs: BTreeSet<_> = self
            .inner
            .config
            .prebuild_outputs
            .get()
            .values()
            .flatten()
            .cloned()
            .collect();
        let (root, settings) = self.build_volume();
        let disk = volume_space(&root);
        let (slots, ordinary_free, slot_holders) = self.slot_availability();
        let mut pressure = DispatchPressure {
            free_gb: disk.map(|disk| disk.available / BYTES_PER_GIB),
            tree_ceiling_gb: Some(settings.tree_ceiling_gb),
            build_slots: slots.total,
            build_slots_free: ordinary_free,
            slot_holders,
            queue_seconds,
            recovery_seconds,
            cpu_percent,
            outputs: outputs.into_iter().collect(),
            ..DispatchPressure::default()
        };
        if let Ok(status) = self.status() {
            for tree in status
                .trees
                .into_iter()
                .filter(|tree| tree.kind == Kind::Ticket)
            {
                let present = || {
                    if tree.built_commit.is_none() {
                        return Vec::new();
                    }
                    pressure
                        .outputs
                        .iter()
                        .filter(|output| choice::missing(&tree.path, &[output.as_str()]) == 0)
                        .cloned()
                        .collect()
                };
                if tree.state == "free" {
                    pressure.free_trees.push(present());
                } else if tree.state == "leased"
                    && let Some(ticket) = tree
                        .ticket
                        .as_ref()
                        .and_then(|id| TicketId::new(id.clone()).ok())
                {
                    pressure.leased.insert(ticket, present());
                }
            }
        }
        pressure
    }
}

/// Measuring all existing outputs can take longer than a heartbeat. Run one scan at a
/// time and reuse its result between scans. Builds measure individual trees separately
/// when enforcing the ceiling. The scan also finds how much of the volume other files use, and
/// clears free trees when that leaves too little room for them all.
#[derive(Default)]
pub(crate) struct LargestTree {
    next_scan: Option<Timestamp>,
    pending: Option<Receiver<Option<u64>>>,
    largest: Option<u64>,
}

impl LargestTree {
    pub(crate) fn sample(&mut self, trees: &Trees, now: Timestamp) -> Option<u64> {
        if let Some(pending) = &self.pending {
            match pending.try_recv() {
                Ok(Some(largest)) => self.largest = Some(largest),
                Err(TryRecvError::Empty) => return self.largest,
                Ok(None) | Err(TryRecvError::Disconnected) => {
                    self.next_scan = Some(now.plus_seconds(60.0));
                }
            }
            self.pending = None;
        }
        if self.next_scan.is_none_or(|next| now >= next) {
            self.next_scan = Some(now.plus_seconds(15.0 * 60.0));
            let (send, receive) = mpsc::channel();
            let trees = trees.clone();
            if thread::Builder::new()
                .name("measure-largest-tree".to_owned())
                .spawn(move || {
                    let largest = trees.measure_volume();
                    let _ = send.send(largest);
                    if let Err(error) = trees.clear_trees_that_do_not_fit() {
                        eprintln!("ignite: cannot clear a tree from the full volume: {error}");
                    }
                })
                .is_ok()
            {
                self.pending = Some(receive);
            }
        }
        self.largest
    }
}
