//! Running one piece of work per file on a few threads at once. A version's download spends its
//! time waiting on round trips to the server rather than on the CPU, so several files in flight
//! finish sooner than one after another ([`crate::updater::PARALLEL`]).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, PoisonError};
use std::thread;

/// Runs `work` on each of `items` with up to `width` scoped threads, which take the items in
/// order. Each thread calls `start` first, so that it runs in the scheduling class its caller
/// chose. `work` may send messages, which `heard` receives on the calling thread while the
/// threads run, as a bootstrap's progress does.
///
/// After a result for which `stop` is true, no thread starts another item, and the items under
/// way finish. Returns each finished item's index and result, in the order of `items`.
pub(crate) fn each<T: Sync, R: Send, M: Send>(
    items: &[T],
    width: usize,
    start: fn(),
    work: impl Fn(&T, &Sender<M>) -> R + Sync,
    stop: impl Fn(&R) -> bool + Sync,
    mut heard: impl FnMut(M),
) -> Vec<(usize, R)> {
    let next = AtomicUsize::new(0);
    let stopping = AtomicBool::new(false);
    let done = Mutex::new(Vec::with_capacity(items.len()));
    let (sender, messages) = mpsc::channel();
    thread::scope(|scope| {
        let (work, stop, next, stopping, done) = (&work, &stop, &next, &stopping, &done);
        for _ in 0..width.clamp(1, items.len().max(1)) {
            let sender = sender.clone();
            scope.spawn(move || {
                start();
                while !stopping.load(Ordering::Acquire) {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else {
                        break;
                    };
                    let result = work(item, &sender);
                    if stop(&result) {
                        stopping.store(true, Ordering::Release);
                    }
                    done.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((index, result));
                }
            });
        }
        // The channel ends when the last thread drops its sender.
        drop(sender);
        for message in messages {
            heard(message);
        }
    });
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|&(index, _)| index);
    done
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;

    use super::*;

    #[test]
    fn every_item_runs_once_and_results_come_back_in_order() {
        let items: Vec<u32> = (0..20).collect();
        let mut heard = Vec::new();
        let done = each(
            &items,
            4,
            || {},
            |&item, sender| {
                sender.send(item).unwrap();
                item * 2
            },
            |_| false,
            |message| heard.push(message),
        );
        let expected: Vec<(usize, u32)> = (0..20).map(|i| (i as usize, i * 2)).collect();
        assert_eq!(done, expected);
        heard.sort_unstable();
        assert_eq!(heard, items);
    }

    #[test]
    fn up_to_width_items_run_at_once() {
        // Each item waits until four are under way, so this ends only if four threads run.
        let barrier = Barrier::new(4);
        let done = each(
            &[0; 4],
            4,
            || {},
            |_, _: &Sender<()>| {
                barrier.wait();
            },
            |()| false,
            |()| {},
        );
        assert_eq!(done.len(), 4);
    }

    #[test]
    fn a_stopping_result_starts_no_more_items() {
        let items: Vec<u32> = (0..100).collect();
        let done = each(
            &items,
            1,
            || {},
            |&item, _: &Sender<()>| item,
            |&result| result == 3,
            |()| {},
        );
        assert_eq!(done.len(), 4);
    }
}
