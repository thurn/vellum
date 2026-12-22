//! Wall time during which every active thread of a check command is blocked.
//!
//! The activity's wait tally serves the hub and follows the innermost wait across the
//! activity. The command's output also needs the time that each stage lost to waits.
//! While a batch of families runs, the parent joins them and each unfinished family
//! can make progress independently.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::thread::{self, ThreadId};

use ignite_core::time::Timestamp;

use super::{Activity, Wait, current, lock};
use crate::steps::waited::BUILDING_PREFIX;

pub(super) struct Timing {
    since: Timestamp,
    active: HashSet<ThreadId>,
    pending: usize,
    spans: Vec<(Timestamp, Timestamp)>,
    by_wait: BTreeMap<(u64, String), i64>,
}

impl Timing {
    pub(super) fn charge(&mut self, waits: &[Wait], now: Timestamp) {
        let since = std::mem::replace(&mut self.since, now);
        if now <= since || self.pending != 0 || self.active.is_empty() {
            return;
        }
        let blocked: Option<Vec<_>> = self
            .active
            .iter()
            .map(|thread| {
                on_thread(waits, *thread).filter(|wait| !wait.what.starts_with(BUILDING_PREFIX))
            })
            .collect();
        if let Some(blocked) = blocked {
            self.spans.push((since, now));
            for wait in blocked {
                *self
                    .by_wait
                    .entry((wait.id, wait.what.clone()))
                    .or_default() += now.millis() - since.millis();
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct WaitTime {
    pub(crate) spans: Vec<(Timestamp, Timestamp)>,
    pub(crate) longest: Option<String>,
}

fn on_thread(waits: &[Wait], thread: ThreadId) -> Option<&Wait> {
    waits.iter().rev().find(|wait| wait.thread == Some(thread))
}

impl Activity {
    /// The current reason for one host request's wait. Other requests can be
    /// building or waiting for different resources within this same activity.
    pub(crate) fn thread_wait(&self, thread: ThreadId) -> Option<String> {
        on_thread(&lock(&self.state).waits, thread).map(|wait| wait.what.clone())
    }

    fn change_timing<T>(&self, change: impl FnOnce(&mut Timing) -> T) -> Option<T> {
        let mut state = lock(&self.state);
        let state = &mut *state;
        let timing = state.timing.as_mut()?;
        timing.charge(&state.waits, self.clock.now());
        Some(change(timing))
    }
}

/// Starts measuring the current command or gate. Dropping the guard also clears
/// the measurement when an early reply leaves no timing line to render.
pub(crate) fn measure() -> Measurement {
    Measurement(current().filter(|activity| {
        let mut state = lock(&activity.state);
        if state.timing.is_some() {
            return false;
        }
        state.timing = Some(Timing {
            since: activity.clock.now(),
            active: HashSet::from([thread::current().id()]),
            pending: 0,
            spans: Vec::new(),
            by_wait: BTreeMap::new(),
        });
        true
    }))
}

pub(crate) struct Measurement(Option<Arc<Activity>>);

impl Measurement {
    pub(crate) fn finish(mut self) -> WaitTime {
        let Some(activity) = self.0.take() else {
            return WaitTime::default();
        };
        let mut state = lock(&activity.state);
        let mut timing = state.timing.take().expect("measurement is active");
        timing.charge(&state.waits, activity.clock.now());
        WaitTime {
            spans: timing.spans,
            longest: timing
                .by_wait
                .into_iter()
                .max_by_key(|((id, _), millis)| (*millis, std::cmp::Reverse(*id)))
                .map(|((_, what), _)| what),
        }
    }
}

impl Drop for Measurement {
    fn drop(&mut self) {
        if let Some(activity) = &self.0 {
            lock(&activity.state).timing = None;
        }
    }
}

/// Counts a family as able to work until it starts and reports its first wait.
/// The parent resumes counting as soon as the batch returns.
pub(crate) fn fork(activity: Option<&Arc<Activity>>, children: usize) -> Option<Fork<'_>> {
    let activity = activity?;
    let parent = thread::current().id();
    activity
        .change_timing(|timing| {
            if !timing.active.remove(&parent) {
                return None;
            }
            timing.pending += children;
            Some(Fork { activity, parent })
        })
        .flatten()
}

pub(crate) struct Fork<'a> {
    activity: &'a Activity,
    parent: ThreadId,
}

impl Fork<'_> {
    pub(crate) fn enter(&self) -> Child<'_> {
        let thread = thread::current().id();
        self.activity.change_timing(|timing| {
            timing.pending -= 1;
            timing.active.insert(thread);
        });
        Child {
            activity: self.activity,
            thread,
        }
    }
}

impl Drop for Fork<'_> {
    fn drop(&mut self) {
        self.activity
            .change_timing(|timing| timing.active.insert(self.parent));
    }
}

pub(crate) struct Child<'a> {
    activity: &'a Activity,
    thread: ThreadId,
}

impl Drop for Child<'_> {
    fn drop(&mut self) {
        self.activity
            .change_timing(|timing| timing.active.remove(&self.thread));
    }
}
