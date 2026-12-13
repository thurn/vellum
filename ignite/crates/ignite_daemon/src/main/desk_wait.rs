//! Hold a newly free ticket checkout until the client collects its lease.
use super::{Duration, Served, SessionId, TicketId, TreeId, TreeLease, Trees, lock};
/// Keeps a tree that came free for a waiting `ignite start` until the client's next try, and
/// gives it back to the free trees if no try collects it within `hold`.
pub(super) fn hold_for_next_try(
    served: &Served,
    trees: &Trees,
    key: (TicketId, SessionId),
    lease: TreeLease,
    hold: Duration,
) {
    let tree = lease.tree.clone();
    lock(served).insert(key.clone(), lease);
    let (served, trees) = (served.clone(), trees.clone());
    std::thread::spawn(move || {
        std::thread::sleep(hold);
        release_unclaimed(&served, &trees, &key, &tree);
    });
}

/// Gives the tree held for `key` back to the free trees, unless the client collected it (or a
/// later wait replaced it with another tree) in the meantime.
pub(super) fn release_unclaimed(
    served: &Served,
    trees: &Trees,
    key: &(TicketId, SessionId),
    tree: &TreeId,
) {
    let mut held = lock(served);
    if held.get(key).is_some_and(|lease| lease.tree == *tree)
        && let Some(lease) = held.remove(key)
    {
        drop(held);
        trees.abandon(&lease);
    }
}
