use std::path::Path;
use std::process::Command;

use super::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "T")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "T")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn commit(dir: &Path, file: &str) -> Commit {
    let path = dir.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, file).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", file]);
    Commit::new(git(dir, &["rev-parse", "HEAD"])).unwrap()
}

/// A change to Ignite's source on the release branch after the executable's commit makes it
/// behind; a change elsewhere does not.
#[test]
fn only_a_newer_change_to_ignite_makes_the_executable_behind() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-cloud-version-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "master"]);
    let built = commit(&dir, "ignite/a.rs");
    let elsewhere = commit(&dir, "engine/b.rs");
    assert_eq!(
        compare(&dir, &elsewhere, Some(&built)).unwrap(),
        Version::Current
    );
    assert_eq!(compare(&dir, &elsewhere, None).unwrap(), Version::Unknown);
    let newer = commit(&dir, "ignite/c.rs");
    let tip = commit(&dir, "engine/d.rs");
    // A published staging build can differ elsewhere, but not in the workspace or toolchain.
    assert_eq!(binary::matching(&dir, &tip, &built.to_string()), None);
    let recent = format!("{built}\n{newer}");
    assert_eq!(binary::matching(&dir, &tip, &recent), Some(newer.clone()));
    // With no build of the release, a start takes the newest published one that it contains and
    // keeps its own when that is as new. A build of a commit outside the release never counts.
    let latest = commit(&dir, "ignite/e.rs");
    let near = |own: &Commit, recent: &str| binary::nearest(&dir, &latest, own, recent);
    let published = format!("{}\n{newer}\n{built}", "f".repeat(40));
    assert_eq!(near(&built, &published), Some(newer.clone()));
    assert_eq!(near(&newer, &published), Some(newer.clone()));
    assert_eq!(near(&tip, &published), Some(tip.clone()));
    assert_eq!(near(&built, &"f".repeat(40)), None);
    let store = ExecutableStore::new(dir.join(".git/bin"));
    store.store(&newer, &dir.join("ignite/c.rs")).unwrap();
    assert_eq!(binary::stored(&dir, &tip, &store), Some(newer.clone()));
    assert_eq!(binary::stored(&dir, &latest, &store), None);
    store.store(&latest, &dir.join("ignite/e.rs")).unwrap();
    let changed = commit(&dir, "rust-toolchain.toml");
    assert_eq!(binary::stored(&dir, &changed, &store), None);
    store.store(&changed, &dir.join("ignite/e.rs")).unwrap();
    let configured = commit(&dir, ".cargo/config.toml");
    assert_eq!(binary::stored(&dir, &configured, &store), None);
    assert_eq!(binary::matching(&dir, &changed, &recent), None);
    assert_eq!(
        compare(&dir, &tip, Some(&built)).unwrap(),
        Version::Behind {
            newest: newer.clone(),
            master: tip.clone()
        }
    );
    assert_eq!(compare(&dir, &tip, Some(&tip)).unwrap(), Version::Current);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A clone has only branches, so the release ref outside `refs/heads/` is compared only after
/// [`fetch_release`] brings it in.
#[test]
fn a_release_ref_outside_the_branches_is_fetched_before_it_is_compared() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-cloud-release-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let origin = dir.join("origin");
    std::fs::create_dir_all(&origin).unwrap();
    git(&origin, &["init", "-q", "-b", "master"]);
    let built = commit(&origin, "ignite/a.rs");
    git(&origin, &["checkout", "-q", "-b", "next"]);
    let released = commit(&origin, "ignite/b.rs");
    git(
        &origin,
        &["update-ref", "refs/ignite/release", released.as_str()],
    );
    git(&origin, &["checkout", "-q", "master"]);
    git(&origin, &["branch", "-q", "-D", "next"]);
    git(&dir, &["clone", "-q", "origin", "clone"]);
    let clone = dir.join("clone");
    let release = "refs/ignite/release";
    assert!(refs::cached_tip(&clone, "origin", release).is_err());
    let first = fetch_release(&clone, "origin", release).unwrap();
    assert_eq!(first, released);
    assert_eq!(
        compare(&clone, &first, Some(&built)).unwrap(),
        Version::Behind {
            newest: released.clone(),
            master: released.clone(),
        }
    );

    git(&origin, &["checkout", "-q", "--detach", released.as_str()]);
    let later = commit(&origin, "ignite/c.rs");
    git(&origin, &["update-ref", release, later.as_str()]);
    let current = fetch_release(&clone, "origin", release).unwrap();
    assert_eq!(current, later);
    assert_eq!(
        compare(&clone, &current, Some(&first)).unwrap(),
        Version::Behind {
            newest: later.clone(),
            master: later
        }
    );
    // A second fetch may update the tracking ref. Compare the commit from the call we made.
    assert_eq!(
        compare(&clone, &first, Some(&first)).unwrap(),
        Version::Current
    );
    assert!(fetch_release(&clone, "nowhere", release).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A shallow clone, as a cloud container checks out, gets the commits it lacks, so a range from
/// the remote's tip back to an older commit resolves; a full clone is left alone.
#[test]
fn a_shallow_clone_is_deepened_and_a_full_one_left_alone() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-cloud-shallow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let origin = dir.join("origin");
    std::fs::create_dir_all(&origin).unwrap();
    git(&origin, &["init", "-q", "-b", "master"]);
    let old = commit(&origin, "a.rs");
    commit(&origin, "b.rs");
    let url = format!("file://{}", origin.display());
    git(&dir, &["clone", "-q", "--depth", "1", &url, "clone"]);
    let clone = dir.join("clone");
    assert!(
        Command::new("git")
            .current_dir(&clone)
            .args(["cat-file", "-e", old.as_str()])
            .status()
            .map(|status| !status.success())
            .unwrap()
    );
    assert!(unshallow(&clone, "origin").unwrap());
    git(&clone, &["log", "--format=%an", &format!("{old}..HEAD")]);
    assert!(!unshallow(&clone, "origin").unwrap());
    let _ = std::fs::remove_dir_all(&dir);
}

#[derive(Default)]
struct Reports(std::sync::Mutex<Vec<String>>);

impl ProgressSink for Reports {
    fn progress(&self, stage: &str) -> Result<()> {
        self.0.lock().unwrap().push(stage.to_owned());
        Ok(())
    }
}

/// A session that is behind twice builds both times in the same worktree, so the second build
/// starts from the first one's output, and each commit's executable is stored under its own name.
#[test]
fn a_second_rebuild_uses_the_first_ones_worktree() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-cloud-rebuild-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    let source = repo.join("ignite/src");
    std::fs::create_dir_all(&source).unwrap();
    git(&repo, &["init", "-q", "-b", "master"]);
    std::fs::write(
        repo.join("ignite/Cargo.toml"),
        "[package]\nname = \"ignite_cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [[bin]]\nname = \"ignite\"\npath = \"src/main.rs\"\n\n[workspace]\n",
    )
    .unwrap();
    let release = |says: &str| {
        let main = format!("fn main() {{ println!(\"{says}\"); }}\n");
        std::fs::write(source.join("main.rs"), main).unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", says]);
        Commit::new(git(&repo, &["rev-parse", "HEAD"])).unwrap()
    };
    let work = dir.join("update");
    let mut own = dir.join("bin").join("0".repeat(40)).join("ignite");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, "").unwrap();
    let unrelated = repo.join("other/input");
    std::fs::create_dir_all(unrelated.parent().unwrap()).unwrap();
    std::fs::write(&unrelated, "ticket").unwrap();
    for says in ["first", "second"] {
        let commit = release(says);
        assert!(!is_stored(&own, &commit));
        let reports = Arc::new(Reports::default());
        let sink: Arc<dyn ProgressSink> = reports.clone();
        let update = || {
            rebuild(&repo, &own, &commit, Need::Release, &work, Some(&sink))
                .unwrap()
                .unwrap()
        };
        let newer = update();
        assert_eq!(update(), newer);
        assert_eq!(
            *reports.0.lock().unwrap(),
            [
                "checkout-binary",
                "land-release-build",
                "land-release-build-finished"
            ]
        );
        assert!(!work.join(BUILD_TREE).join("other/input").exists());
        assert_eq!(std::fs::read_to_string(&unrelated).unwrap(), "ticket");
        assert!(is_stored(&own, &commit));
        assert_eq!(ExecutableStore::version_of(&newer), Some(commit));
        let output = Command::new(&newer).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), says);
        own = newer;
    }
    let trees = git(&repo, &["worktree", "list", "--porcelain"]);
    assert_eq!(trees.matches("worktree ").count(), 2, "{trees}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_landing_reuses_matching_mirror_builds_and_compiles_a_stale_release_once() {
    use std::fmt::Write as _;
    use std::fs;

    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-landing-mirror-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    let mirror = dir.join("mirror");
    fs::create_dir_all(&mirror).unwrap();
    let builds = dir.join("builds");
    let (published, equivalent, current) = landing_releases(&repo, &builds);
    let [published_index, published_part] = publish_binary(&mirror, &published);
    let [equivalent_index, equivalent_part] = publish_binary(&mirror, &equivalent);
    let recent = "ignite-linux-recent-v1.txt";
    // The release may lag more than eight entries behind the mirror's staging builds.
    let mut recent_list = String::new();
    for i in 1..=8 {
        writeln!(recent_list, "{i:040x}").unwrap();
    }
    writeln!(recent_list, "{published}").unwrap();
    fs::write(mirror.join(recent), &recent_list).unwrap();

    let update = |label: &str, release: &Commit, unavailable| {
        landing_update(&repo, &dir.join(label), &mirror, release, unavailable)
    };
    let (output, steps, requests) = update("matching", &equivalent, None);
    assert_eq!(output.trim(), "published");
    assert_eq!(steps, ["checkout-binary"]);
    assert_eq!(
        requests,
        [format!("/{recent}"), published_index, published_part]
    );
    assert!(!builds.exists());

    // The exact release's part index can be visible before the recent list exists.
    fs::remove_file(mirror.join(recent)).unwrap();
    let (output, steps, requests) = update("unlisted", &equivalent, None);
    assert_eq!(output.trim(), "published");
    assert_eq!(steps, ["checkout-binary"]);
    assert_eq!(
        requests,
        [format!("/{recent}"), equivalent_index, equivalent_part]
    );
    assert!(!builds.exists());

    fs::write(mirror.join(recent), recent_list).unwrap();
    let (output, steps, requests) = update("stale", &current, Some(binary::Unavailable::Stale));
    assert_eq!(output.trim(), "current release");
    assert_eq!(
        steps,
        [
            "checkout-binary",
            "land-release-build",
            "land-release-build-finished"
        ]
    );
    assert_eq!(
        requests,
        [
            format!("/{recent}"),
            format!("/ignite-linux-{current}.tar.zst.parts")
        ]
    );
    assert_eq!(fs::read_to_string(builds).unwrap(), "build\n");

    let work = dir.join("inspect");
    let store = ExecutableStore::new(work.join("bin"));
    fs::create_dir(&work).unwrap();
    let lookup = || {
        with_mirror(&mirror, |url| {
            binary::install_from(&repo, &current, Need::Release, &work, &store, url).err()
        })
        .0
    };
    fs::remove_file(mirror.join(recent)).unwrap();
    assert_eq!(lookup(), Some(binary::Unavailable::Missing));
    fs::write(
        mirror.join(format!("ignite-linux-{current}.tar.zst.parts")),
        "invalid index",
    )
    .unwrap();
    assert_eq!(lookup(), Some(binary::Unavailable::Unusable));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
fn landing_update(
    repo: &Path,
    work: &Path,
    mirror: &Path,
    release: &Commit,
    unavailable: Option<binary::Unavailable>,
) -> (String, Vec<String>, Vec<String>) {
    let old = Commit::new("0".repeat(40)).unwrap();
    let own = ExecutableStore::new(work.join("bin")).path(&old);
    let reports = Arc::new(Reports::default());
    let sink: Arc<dyn ProgressSink> = reports.clone();
    let (executable, requests) = with_mirror(mirror, |url| {
        rebuild_with(
            repo,
            &own,
            release,
            Need::Release,
            work,
            Some(&sink),
            |store| {
                let result = binary::install_from(repo, release, Need::Release, work, store, url);
                assert_eq!(result.as_ref().err().copied(), unavailable);
                result
            },
        )
        .unwrap()
        .unwrap()
    });
    assert_eq!(
        ExecutableStore::version_of(&executable).as_ref(),
        Some(release)
    );
    let output = Command::new(&executable).output().unwrap();
    assert!(output.status.success());
    let steps = reports.0.lock().unwrap().clone();
    (String::from_utf8(output.stdout).unwrap(), steps, requests)
}

#[cfg(unix)]
fn landing_releases(repo: &Path, builds: &Path) -> (Commit, Commit, Commit) {
    use std::fs;

    fs::create_dir_all(repo.join("ignite/src")).unwrap();
    git(repo, &["init", "-q", "-b", "master"]);
    fs::write(
        repo.join("ignite/Cargo.toml"),
        "[package]\nname = \"ignite_cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [[bin]]\nname = \"ignite\"\npath = \"src/main.rs\"\n\n[workspace]\n",
    )
    .unwrap();
    fs::write(
        repo.join("ignite/build.rs"),
        format!(
            "use std::io::Write;\nfn main() {{\n\
             writeln!(std::fs::OpenOptions::new().create(true).append(true).open({builds:?}).unwrap(), \"build\").unwrap();\n}}\n"
        ),
    )
    .unwrap();
    let source = repo.join("ignite/src/main.rs");
    fs::write(&source, "fn main() { println!(\"published\"); }\n").unwrap();
    let published = commit(repo, "unrelated/published");
    let equivalent = commit(repo, "unrelated/released");
    fs::write(source, "fn main() { println!(\"current release\"); }\n").unwrap();
    let current = commit(repo, "unrelated/next-release");
    (published, equivalent, current)
}

#[cfg(unix)]
fn publish_binary(mirror: &Path, commit: &Commit) -> [String; 2] {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    let exe = mirror.join("ignite");
    fs::write(&exe, "#!/bin/sh\nprintf 'published\\n'\n").unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
    let tar = Command::new("tar")
        .current_dir(mirror)
        .env("COPYFILE_DISABLE", "1")
        .args(["-cf", "-", "ignite"])
        .output()
        .unwrap();
    assert!(tar.status.success());
    let archive = zstd::encode_all(&tar.stdout[..], 1).unwrap();
    let name = format!("ignite-linux-{commit}.tar.zst");
    let part = format!("{name}.part-00");
    fs::write(mirror.join(&part), &archive).unwrap();
    fs::write(
        mirror.join(format!("{name}.parts")),
        format!("{part} {}\n", archive.len()),
    )
    .unwrap();
    [format!("/{name}.parts"), format!("/{part}")]
}

#[cfg(unix)]
fn with_mirror<T>(mirror: &Path, run: impl FnOnce(&str) -> T) -> (T, Vec<String>) {
    struct Unblock<'a>(&'a tiny_http::Server);
    impl Drop for Unblock<'_> {
        fn drop(&mut self) {
            self.0.unblock();
        }
    }

    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.server_addr());
    std::thread::scope(|scope| {
        let requests = scope.spawn(|| {
            let mut paths = Vec::new();
            for request in server.incoming_requests() {
                let path = request.url().to_owned();
                let response = match std::fs::read(mirror.join(path.trim_start_matches('/'))) {
                    Ok(body) => tiny_http::Response::from_data(body),
                    Err(_) => tiny_http::Response::from_data([]).with_status_code(404),
                };
                request.respond(response).unwrap();
                paths.push(path);
            }
            paths
        });
        let result = {
            let _unblock = Unblock(&server);
            run(&url)
        };
        (result, requests.join().unwrap())
    })
}
