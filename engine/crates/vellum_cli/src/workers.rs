//! Threads that search. The search recurses deeply on some positions, and a thread's default
//! stack (2 MiB for a spawned thread, 1 MiB for the main thread on Windows) overflowed on
//! `just gate` at two ladder rungs. Every thread that searches is started with
//! [`vellum_search::threads::spawn`], with a stack of [`STACK`] bytes.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub use vellum_search::threads::{STACK, spawn};

/// Search workers a command can use, within Ignite's grant when it runs under the daemon.
pub(crate) fn cores() -> usize {
    let available = thread::available_parallelism().map_or(1, usize::from);
    std::env::var("IGNITE_CORES")
        .ok()
        .and_then(|value| value.parse::<std::num::NonZeroUsize>().ok())
        .map_or(available, |grant| grant.get().min(available))
}

/// The cores Ignite grants now: the number in the file `IGNITE_CORES_FILE` names, which the
/// daemon raises as cores free up for a command run with `ignite run --grows`, else [`cores`].
pub(crate) fn granted() -> usize {
    let available = thread::available_parallelism().map_or(1, usize::from);
    std::env::var_os("IGNITE_CORES_FILE")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse::<std::num::NonZeroUsize>().ok())
        .map_or_else(cores, |grant| grant.get().min(available))
}

/// Runs each job once, with at most one worker per granted core.
pub(crate) fn for_each<T: Sync>(items: &[T], grant: usize, job: impl Fn(&T) + Sync) {
    let threads = grant.min(items.len());
    let next = AtomicUsize::new(threads);
    let (next, job) = (&next, &job);
    thread::scope(|scope| {
        for first in &items[..threads] {
            scope.spawn(move || {
                job(first);
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    job(item);
                }
            });
        }
    });
}

/// How long a thread beyond the grant waits before it reads the grant again.
const GRANT_POLL: std::time::Duration = std::time::Duration::from_secs(1);

/// Calls `job` on as many threads at once as Ignite grants cores, until a call returns `false`
/// to say no job is left. A thread per core starts at once, and the threads beyond the grant
/// wait, reading the grant again each second, so the work spreads as the grant grows. On a
/// loaded machine a tournament was granted one core of the 18 it asked for: sized once at the
/// start, it would have played its 20 four-seat games one after another for more than 12
/// hours.
pub(crate) fn growing(job: impl Fn() -> bool + Sync) {
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let done = std::sync::atomic::AtomicBool::new(false);
    let (job, done) = (&job, &done);
    thread::scope(|scope| {
        for i in 0..threads {
            spawn(scope, move || {
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    if i >= granted() {
                        thread::sleep(GRANT_POLL);
                    } else if !job() {
                        done.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            });
        }
    });
}

/// Runs `f` on a thread with a [`STACK`]-byte stack and returns its result, for a command
/// whose search runs on the calling thread. A panic in `f` panics here.
pub fn run<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    thread::scope(|scope| match spawn(scope, f).join() {
        Ok(value) => value,
        Err(panic) => std::panic::resume_unwind(panic),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recurses `depth` frames, each holding a kilobyte the optimizer cannot remove.
    #[inline(never)]
    fn recurse(depth: u32) -> u32 {
        let pad = [depth as u8; 1024];
        let below = if depth == 0 { 0 } else { recurse(depth - 1) };
        below + u32::from(std::hint::black_box(pad)[0] & 1)
    }

    #[test]
    fn a_worker_survives_a_recursion_that_overflows_two_mebibytes() {
        // 8192 frames of more than 1 KiB each need over 8 MiB, far past a 2 MiB stack.
        assert_eq!(run(|| recurse(8192)), 4096);
    }

    #[test]
    fn every_job_runs_once_within_the_grant() {
        for grant in [1, 2] {
            let jobs: [_; 6] = std::array::from_fn(|_| std::sync::OnceLock::new());
            for_each(&jobs, grant, |job| {
                assert!(job.set(thread::current().id()).is_ok());
            });
            let workers: std::collections::HashSet<_> = jobs
                .iter()
                .map(|job| job.get().expect("each job ran"))
                .collect();
            assert_eq!(workers.len(), grant);
        }
    }

    #[test]
    fn a_scoped_worker_returns_its_value() {
        let total = thread::scope(|scope| spawn(scope, || recurse(8192)).join().unwrap());
        assert_eq!(total, 4096);
    }
}
