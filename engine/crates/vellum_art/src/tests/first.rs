//! Hurried images: the scans of the cards on screen download before the rest of a match's,
//! against a local stub server and on a clock the test sets.

use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::retry::{Fake, job, next};
use super::{both, cache_dir, path, stub};
use vellum_net::Limits;

use crate::clock::Clock;
use crate::download::Downloader;
use crate::{ArtError, INTERVAL};

/// A distinct Scryfall id for each `n`.
fn id(n: usize) -> String {
    format!("{n:08x}-4e5f-4a6b-8c7d-9e0f1a2b3c4d")
}

fn downloader(dir: &std::path::Path, origin: &str, clock: &Arc<Fake>) -> Downloader {
    let clock: Arc<dyn Clock> = clock.clone();
    Downloader::new(dir.to_owned(), both(origin), Limits::IMAGES, clock)
}

type Answer = mpsc::Receiver<Result<PathBuf, ArtError>>;

/// Queues a job for each id, in order.
fn queue(downloader: &mut Downloader, ids: impl IntoIterator<Item = usize>) -> Vec<Answer> {
    ids.into_iter()
        .map(|n| {
            let (job, answer) = job(&path(&id(n)));
            downloader.accept(job);
            answer
        })
        .collect()
}

#[test]
fn a_hurried_image_queued_behind_thirty_others_is_downloaded_next() {
    let (_dir, dir) = cache_dir();
    let (origin, requests) = stub(vec![(200, b"hurried"), (200, b"first queued")]);
    let clock = Fake::new();
    let mut downloader = downloader(&dir, &origin, &clock);
    let answers = queue(&mut downloader, 0..31);

    downloader.hurry(path(&id(30)));
    next(&mut downloader, &clock);
    assert_eq!(
        requests.recv().unwrap().line,
        format!("GET {} HTTP/1.1", path(&id(30)))
    );
    assert!(answers[30].try_recv().unwrap().is_ok());

    // The interval is kept after a hurried download, and the queue goes on in order.
    assert_eq!(next(&mut downloader, &clock), INTERVAL);
    assert_eq!(
        requests.recv().unwrap().line,
        format!("GET {} HTTP/1.1", path(&id(0)))
    );
}

#[test]
fn a_job_that_comes_after_its_image_was_hurried_goes_first() {
    let (_dir, dir) = cache_dir();
    let (origin, requests) = stub(vec![(200, b"second"), (200, b"first")]);
    let clock = Fake::new();
    let mut downloader = downloader(&dir, &origin, &clock);
    downloader.hurry(path(&id(2)));
    downloader.hurry(path(&id(1)));
    queue(&mut downloader, 0..3);

    next(&mut downloader, &clock);
    next(&mut downloader, &clock);
    let lines: Vec<String> = requests.iter().take(2).map(|r| r.line).collect();
    let expected: Vec<String> = [1, 2]
        .map(|n| format!("GET {} HTTP/1.1", path(&id(n))))
        .into();
    assert_eq!(
        lines, expected,
        "before the image not hurried, in the order they came"
    );
}

#[test]
fn hurrying_an_image_no_job_asks_for_downloads_nothing() {
    let (_dir, dir) = cache_dir();
    let (origin, requests) = stub(vec![]);
    let clock = Fake::new();
    let mut downloader = downloader(&dir, &origin, &clock);

    downloader.hurry(path(&id(0)));
    assert_eq!(downloader.wait(), None, "nothing is queued");
    assert!(!downloader.step());
    assert_eq!(downloader.started, 0);
    assert!(requests.recv_timeout(Duration::from_millis(10)).is_err());
}

#[test]
fn every_job_for_an_image_is_answered_by_its_one_download() {
    let (_dir, dir) = cache_dir();
    let (origin, requests) = stub(vec![(200, b"image")]);
    let clock = Fake::new();
    let mut downloader = downloader(&dir, &origin, &clock);
    // A board-size face and a full-size face of one card ask for the same scan.
    let board = queue(&mut downloader, [0, 1]);
    let full = queue(&mut downloader, [1]);
    downloader.hurry(path(&id(1)));

    next(&mut downloader, &clock);
    assert!(board[1].try_recv().unwrap().is_ok());
    assert!(full[0].try_recv().unwrap().is_ok());
    assert_eq!(requests.iter().take(1).count(), 1);
    assert!(board[0].try_recv().is_err(), "the other image still waits");
    assert_eq!(downloader.wait(), Some(INTERVAL), "only its job is left");
}
