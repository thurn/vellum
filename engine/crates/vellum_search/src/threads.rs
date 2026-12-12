//! The stack of every thread that searches. The search recurses deeply on some positions, and a
//! thread's default stack (2 MiB for a spawned thread, 1 MiB for the main thread on Windows)
//! overflowed in ladder games and in four-seat Commander tournaments, in the threads that grow
//! several trees at once. The reservation is virtual address space, so it costs no memory
//! until the search uses it.

use std::thread::{self, Scope, ScopedJoinHandle};

/// The stack of a searching thread: 256 MiB.
pub const STACK: usize = 256 << 20;

/// Starts `f` in `scope` on a thread with a [`STACK`]-byte stack.
pub fn spawn<'scope, 'env, T: Send + 'scope>(
    scope: &'scope Scope<'scope, 'env>,
    f: impl FnOnce() -> T + Send + 'scope,
) -> ScopedJoinHandle<'scope, T> {
    thread::Builder::new()
        .stack_size(STACK)
        .spawn_scoped(scope, f)
        .expect("a thread with a large stack starts")
}
