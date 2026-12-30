//! A cloud session's `ignite land` runs the release branch's `ignite` when the session's own is
//! older. The session's executable is a copy of the real one in an executable store, whose folder
//! names the commit it was built from, linked from a folder on `PATH` as the container's setup does.

use super::*;

/// A session that has started its ticket and committed work, and the link its `ignite` runs by.
struct Started {
    cloud: Cloud,
    session: Container,
    id: TicketId,
    link: PathBuf,
}

impl Started {
    fn new(name: &str) -> Started {
        let cloud = Cloud::new(name);
        let (id, code) = cloud.reserved("Alpha doubles a number", SESSION);
        let session = cloud.container("box");
        let transport = cloud.root.join("upload-pack");
        std::fs::write(
            &transport,
            r#"#!/bin/sh
set -eu
cd "$(dirname "$0")"
mode=$(cat transport-mode 2>/dev/null || :)
printf '%s\n' "${mode:-connected}" >> transport-log
case "$mode" in
    denied)
        echo 'fatal: access denied to https://fixture-token@example.invalid/repo' >&2
        echo 'fatal: remote end hung up unexpectedly' >&2
        exit 128 ;;
    transient-once) rm transport-mode ;;
esac
case "$mode" in
    transient*) echo 'fatal: connection reset by https://fixture-token@example.invalid/repo' >&2; exit 128 ;;
esac
exec git upload-pack "$@"
"#,
        )
        .unwrap();
        make_executable(&transport);
        git(
            &session.checkout,
            &[
                "config",
                "remote.origin.uploadpack",
                transport.to_str().unwrap(),
            ],
        );
        for branch in ["staging", "master"] {
            git(
                &session.checkout,
                &[
                    "fetch",
                    "--quiet",
                    "--no-tags",
                    "--dry-run",
                    "origin",
                    branch,
                ],
            );
        }
        assert_eq!(
            std::fs::read_to_string(cloud.root.join("transport-log")).unwrap(),
            "connected\nconnected\n"
        );
        let own = stored(&session, &cloud.remote_rev("master"));
        std::fs::create_dir_all(own.parent().unwrap()).unwrap();
        if std::fs::hard_link(crate::bin::ignite_path(), &own).is_err() {
            std::fs::copy(crate::bin::ignite_path(), &own).unwrap();
        }
        let links = cloud.root.join("links");
        std::fs::create_dir_all(&links).unwrap();
        let link = links.join("ignite");
        std::os::unix::fs::symlink(&own, &link).unwrap();
        let started = Started {
            cloud,
            session,
            id,
            link,
        };
        let listener = started.cloud.listener();
        let (status, text, errors) = started.ignite(&[
            "start",
            started.id.as_str(),
            "--cloud-code",
            &code,
            "--cloud-hub",
            &listener,
        ]);
        assert_eq!(status, Some(0), "{text}{errors}");
        started.session.commit(
            "\npub fn double(a: u32) -> u32 {\n    add(a, a)\n}\n",
            "feat: double a number",
        );
        started
    }

    fn ignite(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let mut paths = vec![self.link.parent().unwrap().to_path_buf()];
        paths.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        let mut command = crate::bin::isolated_command(&self.link);
        command.env("PATH", std::env::join_paths(paths).unwrap());
        self.session.split(command, args)
    }

    /// Lands a change to Ignite's source on the release branch, and returns its commit. The
    /// workspace it leaves does not build.
    fn release_changes_ignite(&self) -> String {
        let work = clone(&self.cloud.root, &self.cloud.remote, "release");
        std::fs::create_dir_all(work.join("ignite")).unwrap();
        std::fs::write(work.join("ignite/Cargo.toml"), "not a manifest\n").unwrap();
        git(&work, &["add", "."]);
        git(&work, &["commit", "-q", "-m", "feat: change ignite"]);
        git(&work, &["push", "-q", "origin", "HEAD:master"]);
        self.cloud.remote_rev("master")
    }

    fn fail_transport(&self, mode: &str) {
        std::fs::write(self.cloud.root.join("transport-mode"), mode).unwrap();
        std::fs::remove_file(self.cloud.root.join("transport-log")).unwrap();
    }

    fn transport_attempts(&self) -> String {
        std::fs::read_to_string(self.cloud.root.join("transport-log")).unwrap()
    }

    fn assert_landed(&self) {
        assert_eq!(self.cloud.ticket(&self.id)["status"], "closed");
    }
}

/// Where the session's executable store keeps the `ignite` built from `commit`.
fn stored(session: &Container, commit: &str) -> PathBuf {
    session.home.join("bin").join(commit).join("ignite")
}

/// A failed read can recover after setup and claim. The retry must pick up the new release,
/// whose fixture executable records its arguments and supplies the exit code.
#[test]
fn a_landing_retries_a_release_transport_error_and_runs_the_newer_ignite_once() {
    let started = Started::new("newest-runs");
    let newest = started.release_changes_ignite();
    let newer = stored(&started.session, &newest);
    let calls = started.cloud.root.join("calls");
    std::fs::create_dir_all(newer.parent().unwrap()).unwrap();
    std::fs::write(
        &newer,
        format!(
            "#!/bin/sh\nprintf '<%s>' \"$@\" >> '{0}'\necho >> '{0}'\necho '{{\"newer\":true}}'\nexit 3\n",
            calls.display()
        ),
    )
    .unwrap();
    make_executable(&newer);

    started.fail_transport("transient-once");
    let (status, text, errors) = started.ignite(&["--json", "land", "-m", "Two words."]);
    assert_eq!(started.transport_attempts(), "transient-once\nconnected\n");
    assert_eq!(status, Some(3), "{text}{errors}");
    assert_eq!(text, "{\"newer\":true}\n", "{errors}");
    assert_eq!(
        std::fs::read_to_string(&calls).unwrap(),
        "<--json><land><-m><Two words.>\n"
    );
    assert_eq!(
        ignite_os::paths::canonicalize(&started.link).unwrap(),
        ignite_os::paths::canonicalize(&newer).unwrap()
    );
    assert_eq!(started.cloud.ticket(&started.id)["status"], "in_progress");
}

/// The newer executable never compares again, even when the release branch moved past it while it
/// was built: the older one names it in the environment.
#[test]
fn an_ignite_run_as_the_newer_one_lands_without_comparing_again() {
    let started = Started::new("newest-once");
    let own = started.cloud.remote_rev("master");
    started.release_changes_ignite();
    let mut command = crate::bin::isolated_command(&started.link);
    command.env("IGNITE_CLOUD_UPDATED_TO", own);
    let (status, text, errors) = started
        .session
        .split(command, &["land", "-m", "Alpha doubles."]);
    assert_eq!(status, Some(0), "{text}{errors}");
    assert!(!errors.contains("ignite at "), "{errors}");
    started.assert_landed();
}

#[test]
fn a_landing_stops_before_the_gate_when_the_newer_ignite_fails_to_build() {
    let started = Started::new("newest-fails");
    let newest = started.release_changes_ignite();
    let pushes = started.cloud.pushes();
    let checkout = &started.session.checkout;
    let head = stdout(&git(checkout, &["rev-parse", "HEAD"]));
    let (status, text, errors) = started.ignite(&["--json", "land", "-m", "Alpha doubles."]);
    assert_eq!(status, Some(1), "{text}{errors}");
    serde_json::from_str::<serde_json::Value>(text.trim())
        .unwrap_or_else(|_| panic!("land answers with JSON: {text}{errors}"));
    assert!(
        text.contains(&format!("cannot prepare ignite at {newest} for land")),
        "{text}"
    );
    let building = format!("step     building ignite at {newest}");
    assert_eq!(errors.matches(&building).count(), 1, "{errors}");
    assert!(
        errors.contains(&format!("step     build of ignite at {newest} failed")),
        "{errors}"
    );
    assert!(
        errors.contains("step     land-release-build took "),
        "{errors}"
    );
    assert!(!stored(&started.session, &newest).exists());
    assert_eq!(started.cloud.ticket(&started.id)["status"], "in_progress");
    assert_eq!(started.cloud.pushes(), pushes);
    assert_eq!(stdout(&git(checkout, &["rev-parse", "HEAD"])), head);
}

#[test]
fn a_landing_on_the_current_ignite_builds_nothing() {
    let started = Started::new("newest-current");
    let (status, text, errors) = started.ignite(&["land", "-m", "Alpha doubles."]);
    assert_eq!(status, Some(0), "{text}{errors}");
    assert!(!errors.contains("ignite at "), "{errors}");
    assert!(!started.session.home.join("update/cloud-tree").exists());
    started.assert_landed();
}

#[test]
fn a_refused_release_fetch_saves_the_head_before_landing() {
    let started = Started::new("newest-refused");
    let checkout = &started.session.checkout;
    let head = stdout(&git(checkout, &["rev-parse", "HEAD"]));
    started.fail_transport("denied");

    let (status, text, errors) = started.ignite(&["land", "-m", "Alpha doubles."]);

    assert_eq!(status, Some(4), "{text}{errors}");
    assert!(
        text.contains("fetching master before ignite land"),
        "{text}"
    );
    assert!(text.contains("access to the remote was refused"), "{text}");
    assert!(text.contains(&format!("saved    {head}")), "{text}");
    assert!(text.contains("ignite release -m"), "{text}");
    assert!(!format!("{text}{errors}").contains("fixture-token"));
    assert!(!format!("{text}{errors}").contains("example.invalid"));
    let saved = format!("refs/ignite/tickets/{}", started.id);
    assert_eq!(started.cloud.remote_rev(&saved), head);
    assert_eq!(started.cloud.pushes(), [(saved, head, false)]);

    // Release hands off the confirmed bundle even while the cloud account is still refused.
    let (status, text, errors) = started.ignite(&["release", "-m", "Release fetch refused."]);
    assert_eq!(status, Some(0), "{text}{errors}");
    assert_eq!(started.cloud.ticket(&started.id)["status"], "open");
    assert_eq!(started.cloud.pushes().len(), 1);
    assert_eq!(started.transport_attempts(), "denied\n");
}

#[test]
fn a_persistent_release_transport_error_stops_before_the_gate_and_saves_the_head() {
    let started = Started::new("newest-offline");
    let checkout = &started.session.checkout;
    let head = stdout(&git(checkout, &["rev-parse", "HEAD"]));
    let cached = started.cloud.remote_rev("master");
    started.release_changes_ignite();
    started.fail_transport("transient");

    let (status, text, errors) = started.ignite(&["land", "-m", "Alpha doubles."]);

    assert_eq!(status, Some(4), "{text}{errors}");
    assert!(
        text.contains("Git transport error persisted after retrying"),
        "{text}"
    );
    assert!(
        text.contains("fetching master before ignite land"),
        "{text}"
    );
    assert!(text.contains("run ignite land again"), "{text}");
    assert!(text.contains(&format!("saved    {head}")), "{text}");
    assert!(!format!("{text}{errors}").contains("fixture-token"));
    assert!(!format!("{text}{errors}").contains("example.invalid"));
    assert_eq!(started.transport_attempts(), "transient\ntransient\n");
    assert_eq!(
        stdout(&git(checkout, &["rev-parse", "origin/master"])),
        cached
    );
    assert_eq!(started.cloud.ticket(&started.id)["status"], "in_progress");
    assert_eq!(
        started.cloud.pushes().last(),
        Some(&(format!("refs/ignite/tickets/{}", started.id), head, false))
    );
    assert!(
        started
            .cloud
            .pushes()
            .iter()
            .all(|(name, _, _)| name != "refs/heads/staging")
    );
}
