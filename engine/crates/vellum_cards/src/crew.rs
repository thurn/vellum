//! Threads that share the work on many cards, and the work inside one card.
//!
//! A card with many mutants can take a hundred times as long to check as another. Sharing only
//! the cards leaves that one card on one thread after every other card is done, so a [`Crew`]
//! also shares what is inside a card: [`Crew::map`] may be called from the work of another
//! `map`, and a thread that runs out of cards goes on to help with the scenarios and mutants of
//! the cards still being checked. The crew never runs more threads than it was made with.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::Scope;

/// A number of threads to share work among.
pub struct Crew {
    /// How many more threads may start. A thread that waits for the others to finish a list
    /// counts as free, so this can be below zero for a moment when it goes on.
    free: AtomicIsize,
    started: AtomicUsize,
}

/// One list being worked through.
struct Job<'a, T, R, F> {
    items: &'a [T],
    work: F,
    /// The index of the next item nobody has taken.
    next: AtomicUsize,
    done: Mutex<Vec<(usize, R)>>,
    /// The panic of the earliest item that panicked.
    panicked: Mutex<Option<(usize, Box<dyn Any + Send>)>>,
}

impl Crew {
    /// A crew of `threads` threads, the calling thread among them.
    pub fn new(threads: usize) -> Self {
        Self {
            free: AtomicIsize::new(isize::try_from(threads.max(1) - 1).unwrap_or(isize::MAX)),
            started: AtomicUsize::new(0),
        }
    }

    /// How many threads the crew has started besides the ones that called [`Crew::map`].
    pub fn started(&self) -> usize {
        self.started.load(Ordering::Relaxed)
    }

    /// What `work` makes of each of `items`, in their order, whichever threads did the work.
    /// Each thread takes the next item when it is done with one. When items panic, this panics
    /// as the earliest of them did, which is the one that would have panicked on one thread.
    pub fn map<T: Sync, R: Send>(&self, items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
        let job = Job {
            items,
            work,
            next: AtomicUsize::new(0),
            done: Mutex::new(Vec::with_capacity(items.len())),
            panicked: Mutex::new(None),
        };
        std::thread::scope(|scope| {
            self.take_items(scope, &job);
            // The scope waits here for the threads it started, so another list can use this one.
            self.free.fetch_add(1, Ordering::Relaxed);
        });
        self.free.fetch_sub(1, Ordering::Relaxed);
        if let Some((_, panic)) = lock(&job.panicked).take() {
            resume_unwind(panic);
        }
        let mut done = std::mem::take(&mut *lock(&job.done));
        done.sort_by_key(|&(i, _)| i);
        done.into_iter().map(|(_, result)| result).collect()
    }

    /// Works through the items of `job` until none is left. Before each one, a free thread is
    /// started to help if there is more than that one to do.
    fn take_items<'scope, T, R, F>(
        &'scope self,
        scope: &'scope Scope<'scope, '_>,
        job: &'scope Job<'_, T, R, F>,
    ) where
        T: Sync,
        R: Send,
        F: Fn(&T) -> R + Sync,
    {
        loop {
            if job.next.load(Ordering::Relaxed) + 1 < job.items.len() && self.claim_thread() {
                scope.spawn(move || {
                    self.take_items(scope, job);
                    self.free.fetch_add(1, Ordering::Relaxed);
                });
            }
            let i = job.next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = job.items.get(i) else { break };
            match catch_unwind(AssertUnwindSafe(|| (job.work)(item))) {
                Ok(result) => lock(&job.done).push((i, result)),
                Err(panic) => {
                    // Leave the items nobody has taken. Every earlier one has been.
                    job.next.fetch_max(job.items.len(), Ordering::Relaxed);
                    let mut first = lock(&job.panicked);
                    if first.as_ref().is_none_or(|&(earliest, _)| i < earliest) {
                        *first = Some((i, panic));
                    }
                }
            }
        }
    }

    /// Takes one of the free threads, if there is one.
    fn claim_thread(&self) -> bool {
        let claimed = self
            .free
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |free| {
                (free > 0).then(|| free - 1)
            })
            .is_ok();
        if claimed {
            self.started.fetch_add(1, Ordering::Relaxed);
        }
        claimed
    }
}

/// The value of `mutex`. No thread panics while it holds one of a job's locks.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;

    use super::*;

    /// Two items that each wait for the other finish only when two threads work on them, here
    /// inside the only item of an outer list, as the scenarios of one slow card are.
    #[test]
    fn threads_with_no_card_left_share_the_work_inside_one() {
        let crew = Crew::new(2);
        let both = Barrier::new(2);
        let made = crew.map(&[10], |&card| {
            crew.map(&[1, 2], |&scenario| {
                both.wait();
                card + scenario
            })
        });
        assert_eq!(made, [[11, 12]]);
    }

    #[test]
    fn a_crew_of_one_starts_no_thread_and_results_keep_their_order() {
        let items: Vec<usize> = (0..100).collect();
        let alone = Crew::new(1);
        let shared = Crew::new(4);
        assert_eq!(alone.map(&items, |i| i * 2), shared.map(&items, |i| i * 2));
        assert_eq!(alone.started(), 0);
        assert!(shared.started() > 0);
    }

    #[test]
    fn the_earliest_panic_is_the_one_reported() {
        let items: Vec<usize> = (0..50).collect();
        for threads in [1, 4] {
            let panic = catch_unwind(AssertUnwindSafe(|| {
                Crew::new(threads).map(&items, |&i| assert!(i < 7, "item {i} panicked"))
            }))
            .expect_err("an item panics");
            let said = panic.downcast_ref::<String>().expect("a message");
            assert_eq!(said, "item 7 panicked", "{threads} threads");
        }
    }
}
