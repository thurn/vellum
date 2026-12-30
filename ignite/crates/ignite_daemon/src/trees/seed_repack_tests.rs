//! Each test builds a small repository whose first-parent line is a cloud tree's history and
//! decides with a fake mirror that holds the packs of the commits it names.

use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

use super::*;

const URL: &str = "https://mirror.example";
const PATHS: [&str; 1] = ["engine/crates/**"];

pub(in super::super) fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A repository with one commit per entry of `files`, each writing that file; returns its path
/// and the commits, oldest first.
fn history(name: &str, files: &[&str]) -> (PathBuf, Vec<Commit>) {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-repack-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main"]);
    git(&dir, &["config", "user.name", "Test"]);
    git(&dir, &["config", "user.email", "test@example.com"]);
    let mut commits = Vec::new();
    for (n, file) in files.iter().enumerate() {
        let path = dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("{n}")).unwrap();
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "--quiet", "-m", &format!("commit {n}")]);
        commits.push(Commit::new(git(&dir, &["rev-parse", "HEAD"])).unwrap());
    }
    (dir, commits)
}

/// Decides for the checkout at `dir` with a mirror holding the packs of `packed`, and returns
/// the commit taken, if any, with every address the decision read.
fn decide(dir: &Path, recorded: &Commit, packed: &[&Commit]) -> (Option<Commit>, Vec<String>) {
    let read = RefCell::new(Vec::new());
    let fetch = |url: &str| {
        read.borrow_mut().push(url.to_owned());
        packed.iter().find_map(|commit| {
            let name = format!("cloud-target-{commit}.tar.zst");
            (url == format!("{URL}/{name}.parts")).then(|| format!("{name}.part-00 10\n"))
        })
    };
    let paths: Vec<String> = PATHS.map(str::to_owned).to_vec();
    let choice = choose(URL, dir, Some(recorded), None, &paths, &fetch).unwrap();
    let taken = match choice {
        Choice::Take(found) => Some(found.commit),
        Choice::Keep(_) => None,
    };
    (taken, read.into_inner())
}

#[test]
fn the_pack_already_unpacked_is_kept() {
    let (dir, c) = history("same", &["engine/crates/a/lib.rs", "src/work.rs"]);
    let (taken, read) = decide(&dir, &c[0], &[&c[0]]);
    assert_eq!(taken, None);
    // The mirror has no list, so commits are looked up one by one: only the worker's own, since
    // the search stops at the unpacked pack.
    assert_eq!(
        read,
        vec![
            format!("{URL}/{}", super::super::lookup::RECENT),
            format!("{URL}/cloud-target-{}.tar.zst.parts", c[1])
        ]
    );
}

#[test]
fn a_newer_pack_with_no_change_under_the_patterns_is_not_taken() {
    let (dir, c) = history(
        "unchanged",
        &["engine/crates/a/lib.rs", "docs/notes.md", "src/work.rs"],
    );
    assert_eq!(decide(&dir, &c[0], &[&c[0], &c[1]]).0, None);
}

#[test]
fn the_newest_pack_after_a_change_under_the_patterns_is_taken() {
    let (dir, c) = history(
        "changed",
        &[
            "engine/crates/a/lib.rs",
            "engine/crates/b/lib.rs",
            "docs/notes.md",
            "docs/more.md",
            "src/work.rs",
        ],
    );
    // The pack of c[3] is newest; the change to engine/crates in c[1] lies between it and the
    // unpacked pack of c[0].
    let (taken, _) = decide(&dir, &c[0], &[&c[0], &c[1], &c[3]]);
    assert_eq!(taken, Some(c[3].clone()));
}

#[test]
fn a_checkout_at_its_packs_commit_reads_nothing() {
    let (dir, c) = history("at-pack", &["engine/crates/a/lib.rs"]);
    let (taken, read) = decide(&dir, &c[0], &[&c[0]]);
    assert_eq!((taken, read), (None, Vec::new()));
}

#[test]
fn a_tree_with_no_unpacked_pack_takes_none() {
    let (dir, _) = history(
        "unrecorded",
        &["engine/crates/a/lib.rs", "engine/crates/a/x.rs"],
    );
    let fetch = |_: &str| -> Option<String> { panic!("nothing is looked up") };
    let choice = choose(URL, &dir, None, None, &[], &fetch).unwrap();
    assert!(matches!(choice, Choice::Keep(_)), "{choice:?}");
    assert_eq!(recorded(&dir), None);
}

#[test]
fn refresh_asks_only_for_listed_packs_and_stops_at_the_recorded_one() {
    use super::super::lookup::{RECENT, name};

    let files: Vec<String> = (0..40).map(|n| format!("engine/crates/a/{n}.rs")).collect();
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let (dir, commits) = history("indexed", &files);
    let pack = &commits[1];
    let address = format!("{URL}/{}.parts", name(pack));
    let read = RefCell::new(Vec::new());
    let fetch = |url: &str| {
        read.borrow_mut().push(url.to_owned());
        if url == address {
            Some(format!("{}.part-00 10\n", name(pack)))
        } else if url == format!("{URL}/{RECENT}") {
            Some(format!("{pack}\n"))
        } else {
            None
        }
    };
    let paths = PATHS.map(str::to_owned);
    let choice = choose(URL, &dir, Some(&commits[0]), None, &paths, &fetch).unwrap();
    assert!(matches!(choice, Choice::Take(found) if &found.commit == pack && found.behind == 38));
    let reads = read.take();
    // One request for the list and one for the pack it names, not one for each commit.
    let list = format!("{URL}/{RECENT}");
    assert_eq!(reads, [list.clone(), address.clone()]);

    let choice = choose(URL, &dir, Some(pack), None, &paths, &fetch).unwrap();
    assert!(matches!(choice, Choice::Keep(_)));
    assert_eq!(read.into_inner(), [list]);
}

/// Of several listed packs, the one nearest the checked-out commit is taken, even when an older
/// one was published after it.
#[test]
fn refresh_takes_the_nearest_listed_pack() {
    use super::super::lookup::{RECENT, name};

    let (dir, commits) = history(
        "nearest-listed",
        &[
            "engine/crates/a/0.rs",
            "engine/crates/a/1.rs",
            "engine/crates/a/2.rs",
            "engine/crates/a/3.rs",
            "engine/crates/a/4.rs",
            "engine/crates/a/5.rs",
        ],
    );
    let list = format!("{}\n{}\n", commits[2], commits[4]);
    let fetch = |url: &str| {
        if url == format!("{URL}/{RECENT}") {
            return Some(list.clone());
        }
        let pack = [&commits[2], &commits[4]]
            .into_iter()
            .find(|commit| url == format!("{URL}/{}.parts", name(commit)))?;
        Some(format!("{}.part-00 10\n", name(pack)))
    };
    let paths = PATHS.map(str::to_owned);
    let choice = choose(URL, &dir, Some(&commits[0]), None, &paths, &fetch).unwrap();
    assert!(
        matches!(&choice, Choice::Take(found) if found.commit == commits[4]),
        "{choice:?}"
    );
}

/// Write a pack with one target directory and a disk admission size that fits the test tree.
pub(in super::super) fn local_pack(source: &Path, commit: &Commit, checkout: &Path) -> String {
    local_pack_of(source, commit, checkout, "out")
}

/// [`local_pack`] whose manifest says its one folder is `holds`.
fn local_pack_of(source: &Path, commit: &Commit, checkout: &Path, holds: &str) -> String {
    use super::super::lookup::DEFAULT_KIND;
    local_pack_kind(DEFAULT_KIND, source, commit, checkout, holds)
}

/// [`local_pack_of`] for a pack of `kind`.
pub(crate) fn local_pack_kind(
    kind: &str,
    source: &Path,
    commit: &Commit,
    checkout: &Path,
    holds: &str,
) -> String {
    use super::super::MANIFEST;
    use super::super::lookup::name_for;

    fs::create_dir_all(source.join("out/debug/incremental")).unwrap();
    fs::write(source.join("out/debug/incremental/new"), "new pack").unwrap();
    let manifest = serde_json::json!({
        "version": 1,
        "commit": commit.as_str(),
        "root": source,
        "cargo_home": cargo_home().unwrap(),
        "rustc": rustc_version(checkout).unwrap(),
        "times": [],
        "sizes": [[holds, 4096]],
        "products": [
            {"name":"viewer", "state":"built", "reason":""},
            {"name":"tool", "state":"omitted", "reason":"no room"},
        ],
    });
    fs::write(source.join(MANIFEST), manifest.to_string()).unwrap();

    let output = Command::new("sh")
        .current_dir(source)
        .env("COPYFILE_DISABLE", "1")
        .args([
            "-c",
            "tar --format ustar -c -f - cloud-pack.json out | zstd -3 -q -c",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let name = name_for(kind, commit);
    let part = format!("{name}.part-00");
    fs::write(source.join(&part), &output.stdout).unwrap();
    fs::write(
        source.join(format!("{name}.parts")),
        format!("{part} {}\n", output.stdout.len()),
    )
    .unwrap();
    format!("file://{}", source.display())
}

type Refresh = (
    Arc<crate::steps::Activity>,
    thread::JoinHandle<Result<Outcome, String>>,
);

fn start_refresh(trees: &Trees, tree: &TreeId, url: &str) -> Refresh {
    start_refresh_after(trees, tree, url, Arc::default(), None)
}

/// [`start_refresh`] in a tree that last built at `built`, and where a build went on without a
/// pack at `passed`.
fn start_refresh_after(
    trees: &Trees,
    tree: &TreeId,
    url: &str,
    built: Arc<Mutex<Option<Commit>>>,
    passed: Option<Commit>,
) -> Refresh {
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    let work = steps.begin(
        crate::steps::Kind::Verb("test".to_owned()),
        crate::steps::Work::default(),
    );
    work.attach_handle(&ignite_core::ids::Handle::new("T-1").unwrap());
    let refresh = {
        let (trees, tree, url, work) = (trees.clone(), tree.clone(), url.to_owned(), work.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            // The test's checkout is in the temporary folder, whose volume can be nearly full
            // on a working machine, and the pack's free-space check must not fail it there.
            let plenty = |_: &Path| Some(1 << 40);
            trees.refresh_cloud_pack_with(
                &tree,
                &url,
                &NextBuild {
                    paths: &["a.txt".to_owned()],
                    built: &|| built.lock().unwrap().clone(),
                    passed: passed.as_ref(),
                    target: Some("out"),
                },
                &super::super::fetch,
                &plenty,
            )
        })
    };
    (work, refresh)
}

/// Returns once the refresh waits for the tree.
fn until_waiting(work: &crate::steps::Activity, refresh: &thread::JoinHandle<impl Sized>) {
    while work.waits().is_empty() {
        assert!(!refresh.is_finished(), "the refresh did not wait");
        thread::yield_now();
    }
}

/// A command of the verb with handle `handle` that runs in the checkout until this is dropped,
/// as its supervisor leaves it: the run's lock and the tree's command lock are held.
pub(crate) struct Running {
    _run: fs::File,
    _tree: fs::File,
}

pub(crate) fn running(trees: &Trees, checkout: &Path, handle: &str) -> Running {
    use crate::supervise::{GROUP, LOCK, Run, SpecFile};

    let dir = checkout.with_file_name(format!("run-{handle}"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(GROUP), "1").unwrap();
    let run = fs::File::create(dir.join(LOCK)).unwrap();
    run.lock().unwrap();
    let tree = crate::trees::command_lock(checkout).unwrap();
    tree.lock_shared().unwrap();
    trees.remember_supervised_command(
        &Run::at(dir),
        &SpecFile {
            args: vec!["just".to_owned(), "recall".to_owned()],
            tree_path: Some(checkout.to_owned()),
            cwd: checkout.to_owned(),
            env: vec![(crate::adopt::HANDLE_VARIABLE.to_owned(), handle.to_owned())],
            queued_s: 0.0,
            jobserver: None,
            build_jobs: None,
            hang_limit_s: None,
            grant: None,
        },
    );
    Running {
        _run: run,
        _tree: tree,
    }
}

/// A checkout one commit past its unpacked pack, and the address of a mirror with the pack of
/// its head.
pub(crate) fn behind_its_mirror() -> (crate::trees::tests::Fixture, String) {
    let fixture = crate::trees::tests::Fixture::checkout_only(2);
    let checkout = &fixture.repo;
    let prior = git(checkout, &["rev-parse", "HEAD^"]);
    fs::write(super::super::record_file(checkout), format!("{prior}\n")).unwrap();
    let head = refs::head(checkout).unwrap();
    let url = local_pack(&checkout.with_file_name("mirror"), &head, checkout);
    (fixture, url)
}

/// `ignite run -- <script>` holds the tree until its script ends. A script that ran `ignite test`
/// stood still for up to two hours: the test's build waited here for the run, to unpack a nearer
/// pack, and the run waited for the test.
#[test]
fn a_test_inside_a_run_builds_without_waiting_for_the_run() {
    let (fixture, url) = behind_its_mirror();
    let tree = TreeId::new(crate::trees::CHECKOUT_TREE).unwrap();
    let before = recorded(&fixture.repo);
    let run = running(&fixture.trees, &fixture.repo, "R-1");

    // The run ends only after the test has, so a wait for it would never end.
    let (work, refresh) = start_refresh(&fixture.trees, &tree, &url);
    let outcome = refresh.join().unwrap().unwrap();
    assert_eq!(
        outcome,
        Outcome::InUse("supervised command R-1 (`just`)".to_owned())
    );
    assert!(work.waits().is_empty());
    assert_eq!(recorded(&fixture.repo), before);
    drop(run);
}

const OWN_CHECK: &str = "supervised command T-1 (`just`)";

/// [`behind_its_mirror`] with an output in the checkout, and trees that send their records.
fn recorded_behind_its_mirror() -> (crate::trees::tests::Fixture, String, TreeId, PathBuf) {
    let (mut fixture, url) = behind_its_mirror();
    fixture.trees = fixture.trees.with_tree_records(
        ignite_core::ids::MachineId::new("cloud-machine").unwrap(),
        "version".to_owned(),
        None,
    );
    let old = fixture.repo.join("out/debug/incremental/old");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(&old, "old pack").unwrap();
    let tree = TreeId::new(crate::trees::CHECKOUT_TREE).unwrap();
    (fixture, url, tree, old)
}

/// The family and text of each contended refresh that `trees` recorded.
fn refreshes(trees: &Trees) -> Vec<(String, String)> {
    let hub = ignite_core::fakes::FakeHub::default();
    crate::outbox::flush(&trees.lock().db, &hub).unwrap();
    hub.stored_records()
        .into_iter()
        .filter(|record| record.verb == "pack-refresh")
        .map(|record| (record.family.unwrap(), record.waiting_for.unwrap()))
        .collect()
}

/// A landing's own checks end by themselves, so its build still waits for them and then starts
/// from the nearer pack. Their outputs stay in place until they end.
#[test]
fn a_build_waits_for_its_own_verbs_commands() {
    let (fixture, url, tree, old) = recorded_behind_its_mirror();
    let own = running(&fixture.trees, &fixture.repo, "T-1");
    let (work, refresh) = start_refresh(&fixture.trees, &tree, &url);
    until_waiting(&work, &refresh);
    let waits = work.waits();
    assert!(waits[0].ends_with(OWN_CHECK), "{waits:?}");
    assert_eq!(fs::read_to_string(&old).unwrap(), "old pack");
    drop(own);
    let outcome = refresh.join().unwrap().unwrap();
    assert!(matches!(outcome, Outcome::Unpacked { .. }), "{outcome:?}");
    let head = refs::head(&fixture.repo).unwrap();
    assert_eq!(
        refreshes(&fixture.trees),
        [(
            "waited".to_owned(),
            format!("{OWN_CHECK}; applied the pack of {head}")
        )]
    );
}

/// Landings waited up to 7 minutes for their own checks and then read in the pack's manifest that
/// it held nothing for the next build. The check here ends only after the refresh has, so a wait
/// for it would never end.
#[test]
fn a_pack_with_nothing_for_the_build_is_left_without_waiting() {
    let (fixture, _, tree, old) = recorded_behind_its_mirror();
    let head = refs::head(&fixture.repo).unwrap();
    let mirror = fixture.repo.with_file_name("mirror-without");
    let url = local_pack_of(&mirror, &head, &fixture.repo, "elsewhere");
    let before = recorded(&fixture.repo);
    let own = running(&fixture.trees, &fixture.repo, "T-1");
    let (work, refresh) = start_refresh(&fixture.trees, &tree, &url);
    let outcome = refresh.join().unwrap().unwrap();
    assert!(matches!(outcome, Outcome::NotUseful(_)), "{outcome:?}");
    assert!(work.waits().is_empty());
    assert_eq!(recorded(&fixture.repo), before);
    assert_eq!(fs::read_to_string(&old).unwrap(), "old pack");
    let [(family, text)] = &refreshes(&fixture.trees)[..] else {
        panic!("one record of the refresh");
    };
    assert_eq!(family, "skipped");
    let expected = format!("{OWN_CHECK}; no pack applied: the pack of {head} holds nothing");
    assert!(text.starts_with(&expected), "{text}");
    drop(own);
}

/// The build that went on without a pack leaves outputs newer than the pack, so the next build
/// of the same commit has nothing to wait for.
#[test]
fn a_refresh_does_not_wait_for_a_build_that_passed_it_by() {
    let (fixture, url, tree, old) = recorded_behind_its_mirror();
    let head = refs::head(&fixture.repo).unwrap();
    let lock = crate::trees::command_lock(&fixture.repo).unwrap();
    lock.lock_shared().unwrap();
    let owner = crate::trees::CommandOwner::new(
        "the build of client in checkout".to_owned(),
        Arc::new(crate::build::BuildProgress::new(None)),
    );
    let build = fixture
        .trees
        .hold_command_lock(&fixture.repo, lock, Some(owner));
    let (work, refresh) =
        start_refresh_after(&fixture.trees, &tree, &url, Arc::default(), Some(head));
    let outcome = refresh.join().unwrap().unwrap();
    assert_eq!(
        outcome,
        Outcome::InUse("the build of client in checkout".to_owned())
    );
    assert!(work.waits().is_empty());
    assert_eq!(fs::read_to_string(&old).unwrap(), "old pack");
    drop(build);

    // A build of an older commit says nothing about this one, so once it ends the pack is taken.
    let (_, refresh) = start_refresh(&fixture.trees, &tree, &url);
    let outcome = refresh.join().unwrap().unwrap();
    assert!(matches!(outcome, Outcome::Unpacked { .. }), "{outcome:?}");
}

/// A build that succeeds during the wait makes the pack older than the tree's outputs, which the
/// refresh would otherwise throw away.
#[test]
fn a_build_that_succeeds_during_the_wait_is_kept() {
    let (fixture, url, tree, old) = recorded_behind_its_mirror();
    let built = Arc::new(Mutex::new(None));
    let own = running(&fixture.trees, &fixture.repo, "T-1");
    let (work, refresh) =
        start_refresh_after(&fixture.trees, &tree, &url, Arc::clone(&built), None);
    until_waiting(&work, &refresh);
    *built.lock().unwrap() = Some(refs::head(&fixture.repo).unwrap());
    drop(own);
    let outcome = refresh.join().unwrap().unwrap();
    assert!(matches!(outcome, Outcome::Skipped(_)), "{outcome:?}");
    assert_eq!(fs::read_to_string(&old).unwrap(), "old pack");
    let [(family, text)] = &refreshes(&fixture.trees)[..] else {
        panic!("one record of the refresh");
    };
    assert_eq!(family, "waited");
    assert!(
        text.contains("; no pack applied: the checkout is at"),
        "{text}"
    );
}

#[test]
fn refresh_waits_for_a_cargo_reader_and_can_be_cancelled() {
    use crate::trees::{CHECKOUT_TREE, command_lock};

    let (fixture, url) = behind_its_mirror();
    let checkout = &fixture.repo;
    let tree = TreeId::new(CHECKOUT_TREE).unwrap();
    let prior = git(checkout, &["rev-parse", "HEAD^"]);
    let head = refs::head(checkout).unwrap();
    let old = checkout.join("out/debug/incremental/old");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(&old, "old pack").unwrap();

    // A Cargo command launched by the supervisor holds this shared lock until it exits.
    let cargo = command_lock(checkout).unwrap();
    cargo.lock_shared().unwrap();
    let generation = cargo.metadata().unwrap().len();

    let (work, refresh) = start_refresh(&fixture.trees, &tree, &url);
    until_waiting(&work, &refresh);
    work.request_stop().unwrap();
    let stopped = refresh.join().unwrap().unwrap_err();
    assert!(stopped.contains("stopped waiting to unpack"), "{stopped}");
    assert!(work.waits().is_empty());
    assert!(!Seeding::involves(checkout));
    assert_eq!(recorded(checkout).unwrap().as_str(), prior);

    let (work, refresh) = start_refresh(&fixture.trees, &tree, &url);
    until_waiting(&work, &refresh);
    assert!(!staging(checkout).exists());
    assert_eq!(fs::read_to_string(&old).unwrap(), "old pack");
    // The build finishes reading the old pack before it releases the command lock.
    drop(cargo);

    let unpacked = refresh.join().unwrap().unwrap();
    assert!(matches!(unpacked, Outcome::Unpacked { commit, .. } if commit == head));
    let next_cargo = command_lock(checkout).unwrap();
    next_cargo.try_lock_shared().unwrap();
    assert!(next_cargo.metadata().unwrap().len() > generation);
    assert!(!old.exists());
    let new = checkout.join("out/debug/incremental/new");
    assert_eq!(fs::read_to_string(new).unwrap(), "new pack");
    assert_eq!(recorded(checkout), Some(head));
}

/// An initial pack that has fallen behind is worth replacing until the tree has built past the
/// newer one: keeping the build then costs less compiling than the swap and what follows it.
#[test]
fn a_build_newer_than_the_packs_is_kept() {
    let (dir, c) = history(
        "built",
        &[
            "engine/crates/a/lib.rs",
            "engine/crates/b/lib.rs",
            "engine/crates/c/lib.rs",
            "src/work.rs",
        ],
    );
    let take = |built: Option<&Commit>| {
        let fetch = |url: &str| {
            let name = format!("cloud-target-{}.tar.zst", c[1]);
            (url == format!("{URL}/{name}.parts")).then(|| format!("{name}.part-00 10\n"))
        };
        let paths = PATHS.map(str::to_owned);
        let choice = choose(URL, &dir, Some(&c[0]), built, &paths, &fetch).unwrap();
        matches!(choice, Choice::Take(_))
    };
    // The start's pack of c[0], with no build since: the pack of c[1] saves compiling `b`.
    assert!(take(None));
    assert!(take(Some(&c[0])));
    // The tree built at c[3], so it holds what the pack of c[1] has and more.
    assert!(!take(Some(&c[3])));
    assert!(!take(Some(&c[1])));
}

#[test]
fn a_pack_whose_changes_were_changed_again_is_not_taken() {
    let (dir, c) = history(
        "again",
        &[
            "engine/crates/a/lib.rs",
            "engine/crates/b/lib.rs",
            "engine/crates/b/lib.rs",
        ],
    );
    assert_eq!(decide(&dir, &c[0], &[&c[1]]).0, None);
}

/// A gate's refresh before a build into `out`: a pack without that directory costs a download
/// and saves nothing, so the tree keeps what it holds.
#[test]
fn a_pack_without_the_directory_about_to_be_built_leaves_the_build() {
    use crate::trees::CHECKOUT_TREE;

    let (fixture, _) = behind_its_mirror();
    let checkout = &fixture.repo;
    let tree = TreeId::new(CHECKOUT_TREE).unwrap();
    let head = refs::head(checkout).unwrap();
    let prior = recorded(checkout);
    let old = checkout.join("out/debug/incremental/old");
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(&old, "old pack").unwrap();
    let refresh = |url: &str| {
        let plenty = |_: &Path| Some(1 << 40);
        let paths = ["a.txt".to_owned()];
        let next = NextBuild {
            paths: &paths,
            built: &|| None,
            passed: None,
            target: Some("out"),
        };
        fixture
            .trees
            .refresh_cloud_pack_with(&tree, url, &next, &super::super::fetch, &plenty)
            .unwrap()
    };

    let mirror = checkout.with_file_name("mirror-without");
    let without = local_pack_of(&mirror, &head, checkout, "elsewhere");
    let outcome = refresh(&without);
    assert!(matches!(outcome, Outcome::NotUseful(_)), "{outcome:?}");
    assert_eq!(recorded(checkout), prior);
    assert_eq!(fs::read_to_string(&old).unwrap(), "old pack");

    let mirror = checkout.with_file_name("mirror-with");
    let outcome = refresh(&local_pack(&mirror, &head, checkout));
    assert!(matches!(outcome, Outcome::Unpacked { .. }), "{outcome:?}");
    assert_eq!(recorded(checkout), Some(head));
}

/// A landing took a nearer pack and then compiled its branch against outputs of the code before
/// its edits. The packing machine's clock can be ahead, so the outputs' own times say nothing.
#[test]
fn a_nearer_packs_outputs_are_older_than_every_edited_file() {
    use crate::trees::seed::set_modified;

    let (fixture, _) = behind_its_mirror();
    let checkout = &fixture.repo;
    let packed = refs::head(checkout).unwrap();
    let mirror = checkout.with_file_name("mirror-ahead");
    let ahead = mirror.join("out/debug/libahead.rlib");
    fs::create_dir_all(ahead.parent().unwrap()).unwrap();
    fs::write(&ahead, "built before the edit").unwrap();
    let hour = std::time::Duration::from_secs(3600);
    set_modified(&ahead, std::time::SystemTime::now() + hour).unwrap();
    let url = local_pack(&mirror, &packed, checkout);

    git(checkout, &["config", "user.name", "Test"]);
    git(checkout, &["config", "user.email", "test@example.com"]);
    fs::write(checkout.join("committed.rs"), "edit").unwrap();
    git(checkout, &["add", "committed.rs"]);
    git(checkout, &["commit", "--quiet", "-m", "edit"]);
    fs::write(checkout.join("uncommitted.rs"), "edit").unwrap();

    let tree = TreeId::new(crate::trees::CHECKOUT_TREE).unwrap();
    let (_, refresh) = start_refresh(&fixture.trees, &tree, &url);
    let outcome = refresh.join().unwrap().unwrap();
    assert!(
        matches!(&outcome, Outcome::Unpacked { commit, .. } if *commit == packed),
        "{outcome:?}"
    );
    let Outcome::Unpacked {
        products,
        age_seconds,
        ..
    } = outcome
    else {
        unreachable!()
    };
    let summary = crate::cloud_trees::pack_summary(true, age_seconds, products.as_deref());
    assert!(summary.starts_with("gate refresh"));
    assert!(summary.contains("viewer built"));
    check_rebuild(checkout, &packed);
    let modified = |path: &str| {
        let meta = fs::metadata(checkout.join(path)).unwrap();
        meta.modified().unwrap()
    };
    for edited in ["committed.rs", "uncommitted.rs"] {
        for output in ["out/debug/libahead.rlib", "out/debug/incremental/new"] {
            assert!(modified(edited) > modified(output), "{edited} {output}");
        }
    }
}

fn check_rebuild(checkout: &Path, packed: &Commit) {
    use ignite_core::inputs::{CrateGraph, Package};
    use ignite_core::protocol::hub::CompileUnit;
    let mut unit = CompileUnit {
        crate_name: "view".into(),
        mode: "build".into(),
        instructions: None,
        cpu_s: 1.0,
        rebuilt: true,
        hash_changed: Some(false),
    };
    // `app` does not depend on `edited`, whose directory is the file committed since the pack.
    let package = |name: &str, dir: &str| Package {
        name: name.into(),
        dir: dir.into(),
        target_dirs: Vec::new(),
        dep_dirs: Vec::new(),
        runtime_dep_dirs: Vec::new(),
        workspace: String::new(),
        root: String::new(),
    };
    let graph = CrateGraph {
        packages: vec![package("app", "app"), package("edited", "committed.rs")],
        ..CrateGraph::default()
    };
    let reason = |name: &str, input: &str, packages: &[&str], units: &[CompileUnit]| {
        let declared = serde_json::from_value(serde_json::json!({
            "build": "cargo build {packages}",
            "inputs": [input],
            "outputs": ["out"],
        }))
        .unwrap();
        let packages: Vec<String> = packages.iter().map(|&p| p.to_owned()).collect();
        super::super::rebuild_reason(checkout, name, &declared, &packages, &graph, units)
    };
    let units = std::slice::from_ref(&unit);
    let changed = Some(format!("input committed.rs changed since pack {packed}"));
    assert_eq!(reason("viewer", "committed.rs", &[], units), changed);
    assert_eq!(reason("viewer", "other.rs", &[], units), None);
    assert_eq!(reason("viewer", "committed.rs", &[], &[]), None);
    assert_eq!(reason("absent", "committed.rs", &[], units), None);
    assert_eq!(
        reason("tool", "committed.rs", &[], units),
        Some(format!("pack {packed} has tool omitted (no room)"))
    );
    assert_eq!(reason("viewer", "crate-closure", &["app"], units), None);
    assert_eq!(
        reason("viewer", "crate-closure", &["edited"], units),
        changed
    );
    // A build of the whole workspace for a subset compiled the edited package too.
    let whole = CompileUnit {
        crate_name: "edited".into(),
        ..unit.clone()
    };
    assert_eq!(
        reason("viewer", "crate-closure", &["app"], &[whole]),
        changed
    );
    unit.hash_changed = Some(true);
    assert!(
        reason("viewer", "other.rs", &[], &[unit])
            .unwrap()
            .contains("different build hash")
    );
}
