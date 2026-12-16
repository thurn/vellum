//! A version's files download several at a time ([`PARALLEL`]).

use std::sync::Condvar;

use super::*;

/// Answers as `stub` does, but holds each answer to a file until `want` file requests are under
/// way at once, so that a download one file at a time never finishes.
struct Gathering {
    stub: Stub,
    want: usize,
    asked: Mutex<usize>,
    all_asked: Condvar,
}

impl Http for Gathering {
    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        if request.url.contains("/files/") && !request.url.ends_with(".zst") {
            let mut asked = self.asked.lock().unwrap();
            *asked += 1;
            self.all_asked.notify_all();
            // A timeout here only catches a hang.
            let (asked, waited) = self
                .all_asked
                .wait_timeout_while(asked, Duration::from_secs(60), |asked| *asked < self.want)
                .unwrap();
            assert!(
                !waited.timed_out(),
                "only {} files asked for at once",
                *asked
            );
        }
        self.stub.get(request)
    }
}

/// Four files of 300 bytes each, which differ.
fn four() -> Vec<(String, Vec<u8>)> {
    (0..4u8)
        .map(|i| (format!("assets/{i}.bin"), vec![i; 300]))
        .collect()
}

/// A poller for `files`, whose server serves `served` for each, holding each answer until all
/// four are asked for.
fn gathering(dir: &Path, files: &[(String, Vec<u8>)], served: &[Vec<u8>]) -> Poller {
    let listed: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), contents.as_slice()))
        .collect();
    let stub = Stub::default();
    stub.manifest(&manifest(11, &listed));
    for ((_, contents), served) in files.iter().zip(served) {
        stub.file(contents, ok(served));
    }
    let (mut poller, _) = poller(dir, &stub);
    poller.http = Box::new(Gathering {
        stub,
        want: PARALLEL,
        asked: Mutex::new(0),
        all_asked: Condvar::new(),
    });
    poller
}

#[test]
fn a_version_downloads_its_files_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let files = four();
    let served: Vec<Vec<u8>> = files.iter().map(|(_, contents)| contents.clone()).collect();
    let mut poller = gathering(dir.path(), &files, &served);
    assert_eq!(poller.poll(), Outcome::Built(SHA.to_owned()));
    let layout = Layout::new(dir.path());
    for (path, contents) in &files {
        assert_eq!(fs::read(layout.version(SHA).join(path)).unwrap(), *contents);
    }
}

#[test]
fn one_wrong_file_among_parallel_downloads_leaves_no_stored_file() {
    let dir = tempfile::tempdir().unwrap();
    let files = four();
    let mut served: Vec<Vec<u8>> = files.iter().map(|(_, contents)| contents.clone()).collect();
    served[2] = vec![9; 300];
    let mut poller = gathering(dir.path(), &files, &served);
    assert!(matches!(poller.poll(), Outcome::Mismatch(_)));
    let layout = Layout::new(dir.path());
    assert!(files_under(&layout.store()).is_empty());
    assert!(!layout.is_complete(SHA));
}

#[test]
fn a_mismatch_ends_other_files_retries_and_the_next_poll_can_succeed() {
    struct RetryClock;
    impl Clock for RetryClock {
        fn wait(&self, shared: &Shared, _: Duration) {
            // A timeout only catches a hang if the mismatch never wakes this worker.
            SystemClock.wait(shared, Duration::from_secs(60));
            assert!(shared.interrupted(false));
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let files = four();
    let mut served: Vec<Vec<u8>> = files.iter().map(|(_, contents)| contents.clone()).collect();
    // The first file is cut short and would retry forever. The last has a bad hash.
    served[0].clear();
    served[3].fill(9);
    let mut poller = gathering(dir.path(), &files, &served);
    poller.clock = Arc::new(RetryClock);
    assert!(matches!(poller.poll(), Outcome::Mismatch(_)));
    assert!(files_under(&Layout::new(dir.path()).store()).is_empty());

    let stub = Stub::default();
    let listed: Vec<_> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), contents.as_slice()))
        .collect();
    stub.manifest(&manifest(11, &listed));
    for (_, contents) in &files {
        stub.file(contents, ok(contents));
    }
    poller.http = Box::new(stub);
    assert_eq!(poller.poll(), Outcome::Built(SHA.to_owned()));
}
