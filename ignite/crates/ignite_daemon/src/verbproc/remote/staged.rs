//! Carry a pending request across the verb process boundary without a second call.
use super::{Arc, BuildFor, BuildWho, PendingGuard, RemoteBuilds, Staged, TreeId, Weak};

#[derive(Default)]
pub(super) struct Peer {
    pub(super) packages: Vec<String>,
    pub(super) program: Option<String>,
}

impl RemoteBuilds {
    pub(super) fn stage(
        &self,
        tree: &TreeId,
        requests: &[(String, Vec<String>, BuildFor)],
    ) -> PendingGuard {
        if requests.len() < 2 {
            return PendingGuard::empty();
        }
        let group = Arc::new(Staged {
            tree: tree.clone(),
            requests: requests.to_vec(),
        });
        let mut groups = crate::handles::lock(&self.staged);
        groups.retain(|entry| entry.strong_count() != 0);
        groups.push(Arc::downgrade(&group));
        PendingGuard::new(group)
    }

    /// Send one other family's original selection through the same host call
    /// used by paired batches. The daemon checks its inputs and features and
    /// retries the caller alone if the combined build fails.
    pub(super) fn peer(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: &BuildFor,
    ) -> Option<Peer> {
        let groups = crate::handles::lock(&self.staged);
        let group = groups
            .iter()
            .rev()
            .filter_map(Weak::upgrade)
            .find(|group| {
                group.tree == *tree
                    && group.requests.iter().any(|(p, selection, owner)| {
                        p == product && selection == packages && owner == who
                    })
            })?;
        group.requests.iter().find_map(|(p, selection, owner)| {
            if BuildWho::from(owner) != BuildWho::from(who) {
                return None;
            }
            if packages.is_empty() && selection.is_empty() && p != product {
                return Some(Peer {
                    program: Some(p.clone()),
                    packages: Vec::new(),
                });
            }
            (p == product && selection != packages && !selection.is_empty()).then(|| Peer {
                packages: selection.clone(),
                program: None,
            })
        })
    }
}
