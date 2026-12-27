//! One landing can outlive the cached results and package read lists of its first pass.
//! A listing proves only which tests exist. Reuse a pass only after keying the test
//! again on the rebased tree, including the files the test itself opened.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{CachedResult, ListingKey, NewResult};

use crate::checks::run_reads::{Lists, RunReads};
use crate::checks::{Checks, GateHistory, OpenTree, Prepared};
use crate::server::Context;

#[derive(Default)]
pub(in crate::checks) struct TestsPassed {
    passes: Mutex<HashMap<CheckName, CachedResult>>,
    reads: Mutex<HashMap<ListingKey, Lists>>,
}

impl OpenTree {
    pub(crate) fn share_history(&mut self, history: &Arc<GateHistory>) {
        self.signals.history = Some(Arc::clone(history));
    }

    pub(in crate::checks) fn release_history(
        &self,
        ctx: &Context,
        name: &str,
    ) -> Option<&GateHistory> {
        self.signals
            .history
            .as_deref()
            .filter(|_| ctx.config.repository.release_family.as_deref() == Some(name))
    }
}

impl Checks {
    pub(in crate::checks) fn lookup_in_tree(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        prepared: &[Prepared],
        options: &crate::checks::RunOptions,
    ) -> Vec<Option<CachedResult>> {
        let mut hits = self.lookup(prepared, options);
        if !options.rerun
            && let Some(name) = ctx.config.repository.release_family.as_deref()
            && let Some(history) = tree.signals.history.as_deref()
        {
            history.tests.reuse(name, prepared, &mut hits);
        }
        hits
    }

    /// Streaming gates call this only after verifying the source snapshot.
    pub(in crate::checks) fn store_results(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        results: &[NewResult],
    ) {
        self.cache.store(results);
        let Some(name) = ctx.config.repository.release_family.as_deref() else {
            return;
        };
        let Some(history) = tree.signals.history.as_deref() else {
            return;
        };
        let mut passes = history
            .tests
            .passes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let now = ctx.clock.now();
        for result in results.iter().filter(|r| r.key.check.family() == name) {
            let check = &result.key.check;
            if result.outcome == Outcome::Pass {
                passes.insert(check.clone(), crate::cache::cached(result, now));
            } else {
                passes.remove(check);
            }
        }
    }
}

impl TestsPassed {
    /// A package can have been run in pieces. Fill gaps only at its exact read-list key.
    pub(in crate::checks) fn with_previous_reads(
        &self,
        key: &ListingKey,
        lists: Option<Lists>,
    ) -> Option<Lists> {
        let mut reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(current) = lists {
            reads.entry(key.clone()).or_default().extend(current);
        }
        reads.get(key).cloned()
    }

    pub(in crate::checks) fn remember_reads(
        &self,
        key: &ListingKey,
        lists: &[(String, Vec<String>)],
    ) {
        let mut reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
        reads
            .entry(key.clone())
            .or_default()
            .extend(lists.iter().cloned());
    }

    /// Prefer the current cache, including its failures. Keep only one pass
    /// per check and never reuse it if the new key lacks the run-time reads.
    fn reuse(&self, name: &str, prepared: &[Prepared], hits: &mut [Option<CachedResult>]) {
        let mut passes = self.passes.lock().unwrap_or_else(PoisonError::into_inner);
        for (test, hit) in prepared.iter().flat_map(|p| &p.keyed).zip(hits) {
            let check = &test.key.check;
            if check.family() != name || !matches!(test.reads, RunReads::Known { .. }) {
                continue;
            }
            match hit {
                Some(current) if current.outcome == Outcome::Pass && current.key == test.key => {
                    passes.insert(check.clone(), current.clone());
                }
                Some(_) => {
                    passes.remove(check);
                }
                None => *hit = passes.get(check).filter(|p| p.key == test.key).cloned(),
            }
        }
    }
}
