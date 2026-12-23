//! Threads that share the work on many cards, and the work inside one card.
//!
//! A card with many mutants can take a hundred times as long to check as another. Sharing only
//! the cards leaves that one card on one thread after every other card is done, so a [`Crew`]
//! also shares what is inside a card: [`Crew::map`] may be called from the work of another
//! `map`, and a thread that runs out of cards goes on to help with the scenarios and mutants of
//! the cards still being checked. The crew never starts a thread past its size.
//!
//! Ignite can raise or lower the cores a command holds while it runs. [`Crew::following`] makes
//! a crew whose size follows that number. A listing of the `oracle` checks that started with one
//! core kept one thread for the 943 seconds it ran, because it read the number only once.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::Scope;

/// A crew that follows a number of cores reads it again each time its threads have taken this
/// many items. Reading it opens a file, and an item can be one short scenario.
const REREAD: usize = 64;

/// A number of threads to share work among.
pub struct Crew {
    /// The threads that may work at once, the calling thread among them.
    size: AtomicUsize,
    /// The threads at work. One that waits for the others to finish a list does not count, so
    /// this can pass `size` for a moment when it goes on.
    busy: AtomicUsize,
    started: AtomicUsize,
    follows: Option<Follows>,
}

/// Where a crew reads its size, and how often.
struct Follows {
    size: fn() -> usize,
    every: usize,
    /// How many times a thread has asked for the size.
    asked: AtomicUsize,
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
            size: AtomicUsize::new(threads.max(1)),
            busy: AtomicUsize::new(1),
            started: AtomicUsize::new(0),
            follows: None,
        }
    }

    /// A crew of as many threads as `size` says, which is asked again while the crew works.
    /// When the number falls, the threads past it stop at their next item.
    pub fn following(size: fn() -> usize) -> Self {
        Self::following_every(size, REREAD)
    }

    fn following_every(size: fn() -> usize, every: usize) -> Self {
        Self {
            follows: Some(Follows {
                size,
                every,
                asked: AtomicUsize::new(0),
            }),
            ..Self::new(size())
        }
    }

    /// The threads that may work now, read again on every [`Follows::every`]th call.
    fn size(&self) -> usize {
        if let Some(follows) = &self.follows
            && (follows.asked.fetch_add(1, Ordering::Relaxed) + 1).is_multiple_of(follows.every)
        {
            self.size.store((follows.size)().max(1), Ordering::Relaxed);
        }
        self.size.load(Ordering::Relaxed)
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
            self.take_items(scope, &job, false);
            // The scope waits here for the threads it started, so another list can use this one.
            self.busy.fetch_sub(1, Ordering::Relaxed);
        });
        self.busy.fetch_add(1, Ordering::Relaxed);
        if let Some((_, panic)) = lock(&job.panicked).take() {
            resume_unwind(panic);
        }
        let mut done = std::mem::take(&mut *lock(&job.done));
        done.sort_by_key(|&(i, _)| i);
        done.into_iter().map(|(_, result)| result).collect()
    }

    /// Works through the items of `job` until none is left. Before each one, a free thread is
    /// started to help if there is more than that one to do. A thread started to help (`helper`)
    /// stops when the crew has become smaller than the threads at work. The caller of
    /// [`Crew::map`] always goes on, so the list is finished.
    fn take_items<'scope, T, R, F>(
        &'scope self,
        scope: &'scope Scope<'scope, '_>,
        job: &'scope Job<'_, T, R, F>,
        helper: bool,
    ) where
        T: Sync,
        R: Send,
        F: Fn(&T) -> R + Sync,
    {
        loop {
            if helper && self.leaves() {
                return;
            }
            if job.next.load(Ordering::Relaxed) + 1 < job.items.len() && self.claim_thread() {
                scope.spawn(move || {
                    self.take_items(scope, job, true);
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
        if helper {
            self.busy.fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// Whether a helping thread stops because more threads work than the crew may have now. It
    /// then no longer counts as busy.
    fn leaves(&self) -> bool {
        let size = self.size();
        self.busy
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |busy| {
                (busy > size).then(|| busy - 1)
            })
            .is_ok()
    }

    /// Takes one of the free threads, if there is one.
    fn claim_thread(&self) -> bool {
        let size = self.size();
        let claimed = self
            .busy
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |busy| {
                (busy < size).then(|| busy + 1)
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

    /// A crew that starts with one thread takes a second when the number it follows rises, here
    /// while its first item runs: the last two items finish only when two threads hold them.
    #[test]
    fn a_crew_grows_with_the_number_it_follows() {
        static CORES: AtomicUsize = AtomicUsize::new(1);
        let crew = Crew::following_every(|| CORES.load(Ordering::Relaxed), 1);
        let both = Barrier::new(2);
        let made = crew.map(&[0, 1, 2], |&item| {
            if item == 0 {
                assert_eq!(crew.started(), 0);
                CORES.store(2, Ordering::Relaxed);
            } else {
                both.wait();
            }
            item
        });
        assert_eq!(made, [0, 1, 2]);
        // With the number back at one, the crew starts no more threads.
        CORES.store(1, Ordering::Relaxed);
        let before = crew.started();
        crew.map(&[1, 2, 3], |&item| item);
        assert_eq!(crew.started(), before);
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
