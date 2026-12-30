//! When express runs prepare and measure their build outputs.

use super::*;

#[derive(Default)]
struct BuildSpace(Mutex<Vec<ignite_core::protocol::host::ExpressBuildStage>>);

impl Builds for BuildSpace {
    fn ensure(&self, _: &TreeId, _: &str, _: &[String]) -> ignite_core::traits::BuildResult {
        panic!("express commands run in their own lane")
    }

    fn express_build(
        &self,
        _: &Path,
        output: &Path,
        stage: ignite_core::protocol::host::ExpressBuildStage,
    ) -> ignite_core::traits::Result<()> {
        assert_eq!(output, Path::new("tool/target"));
        self.0.lock().unwrap().push(stage);
        Ok(())
    }
}

#[test]
fn replay_prepares_only_the_commands_that_can_change_build_outputs() {
    use ignite_core::protocol::host::ExpressBuildStage::{Passed, Prepare};

    let commands = [
        "git --version",
        "git hash-object lib.txt",
        "git rev-parse HEAD",
        "git log -1",
    ];
    let (root, mut lane, _) = lane("build-space", &commands);
    let space = Arc::new(BuildSpace::default());
    lane.builds = Some(space.clone());
    let mut express = section(&lane);
    express.non_build_commands = express.commands[..2].to_vec();
    express.inert = vec!["tool/notes.md".to_owned()];
    express.formatting = vec![ignite_core::formatting::FormatCheck {
        command: commands[1].to_owned(),
        version: "git --version".to_owned(),
        inputs: vec!["format.toml".to_owned()],
    }];
    let git_cli = ignite_git::GitCli {
        repo: lane.repo.clone(),
        remote: "origin".to_owned(),
    };

    let files = vec!["tool/lib.txt".to_owned(), "tool/notes.md".to_owned()];
    let first = commit_files(&lane.repo, &["tool/lib.txt", "tool/notes.md"], "the change");
    let run = lane.run_in(&lane.repo, &express, &files);
    assert!(run.passed(), "{run:?}");
    assert_eq!(
        run.ran.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        commands
    );
    let passed = Expressed::new(first, files.clone(), express.clone(), run);

    // The tip brought in the identical notes as well as an unrelated edit. The new candidate
    // keeps those notes, but its own diff no longer includes them.
    let moved = commit_files(&lane.repo, &["notes.txt"], "an unrelated landing");
    assert!(
        passed
            .carried(&git_cli, &express, &moved, &own())
            .unwrap()
            .unwrap()
            .carried
    );
    assert_eq!(
        std::mem::take(&mut *space.0.lock().unwrap()),
        [Prepare, Passed]
    );

    let reruns = |section: &ignite_core::config::Express, head: &Commit| {
        assert!(
            passed
                .carried(&git_cli, section, head, &own())
                .unwrap()
                .is_none()
        );
        let run = lane.run_in(&lane.repo, section, &own());
        assert!(run.passed(), "{run:?}");
        assert_eq!(
            run.ran
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            section
                .commands
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            std::mem::take(&mut *space.0.lock().unwrap()),
            [Prepare, Passed]
        );
    };

    let mut edited = express.clone();
    edited.commands[0] = "git status --short".to_owned();
    edited.non_build_commands[0] = edited.commands[0].clone();
    reruns(&edited, &moved);

    for file in [
        "tool/lib.txt",
        "tool/other.rs",
        "format.toml",
        "rust-toolchain.toml",
        "tool/Cargo.lock",
        "tool/notes.md",
    ] {
        // Isolate each changed input so an earlier source edit cannot mask stale reuse.
        git(&lane.repo, &["reset", "--hard", moved.as_str()]);
        let changed = commit_files(&lane.repo, &[file], "changed input");
        reruns(&express, &changed);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn edits_to_inert_files_recheck_formatting_and_reuse_builds_until_the_pass_expires() {
    use ignite_core::protocol::host::ExpressBuildStage::{Passed, Prepare};

    let commands = [
        "git hash-object notes.md",
        "git ls-files notes.md",
        "git hash-object lib.txt",
        "git hash-object Cargo.lock",
    ];
    let (root, mut lane, _) = lane("reuse-builds", &commands);
    let clock = Arc::new(ignite_core::fakes::FakeClock::new(
        ignite_core::time::Timestamp::parse("2026-12-28T08:00:00Z").unwrap(),
    ));
    remembering(&mut lane, &clock);
    let space = Arc::new(BuildSpace::default());
    lane.builds = Some(space.clone());
    let mut express = section(&lane);
    express.non_build_commands = express.commands[..2].to_vec();
    express.inert = vec!["tool/notes.md".to_owned()];
    let notes = lane.repo.join("tool/notes.md");
    let files = own();

    fs::write(lane.repo.join("tool/Cargo.lock"), "dependencies").unwrap();
    fs::write(&notes, "first draft").unwrap();
    let run = || lane.run_in(&lane.repo, &express, &files);
    let ran = |run: ExpressRun| {
        assert!(run.passed(), "{run:?}");
        run.ran
            .into_iter()
            .map(|(command, _)| command)
            .collect::<Vec<_>>()
    };
    assert_eq!(ran(run()), commands);
    assert_eq!(
        std::mem::take(&mut *space.0.lock().unwrap()),
        [Prepare, Passed]
    );

    clock.advance(3599.0);
    fs::write(&notes, "second draft").unwrap();
    let edited = run();
    assert_eq!(edited.reused_builds, 2);
    assert!(edited.line().1.contains("reused 2 build commands"));
    assert_eq!(ran(edited), commands[..2]);
    assert!(space.0.lock().unwrap().is_empty());

    clock.advance(2.0);
    assert_eq!(
        ran(run()),
        commands,
        "formatting did not renew the build pass"
    );
    fs::write(lane.repo.join("tool/lib.txt"), "new source").unwrap();
    assert_eq!(ran(run()), commands);

    let mut changed_command = express.clone();
    changed_command.commands[3] = "git hash-object --no-filters Cargo.lock".to_owned();
    let configured = lane.run_in(&lane.repo, &changed_command, &files);
    assert_eq!(ran(configured), changed_command.commands);
    assert_eq!(*space.0.lock().unwrap(), [Prepare, Passed].repeat(3));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_inert_edit_can_still_fail_a_formatting_check() {
    let format = "git diff --no-index --exit-code lib.txt notes.md";
    let (root, mut lane, _) = lane("reuse-builds-format-failure", &[format, "git --version"]);
    let clock = Arc::new(ignite_core::fakes::FakeClock::new(
        ignite_core::time::Timestamp::parse("2026-12-28T08:00:00Z").unwrap(),
    ));
    remembering(&mut lane, &clock);
    let mut express = section(&lane);
    express.non_build_commands = vec![format.to_owned()];
    express.inert = vec!["tool/notes.md".to_owned()];
    let notes = lane.repo.join("tool/notes.md");
    fs::write(&notes, "one").unwrap();
    assert!(lane.run_in(&lane.repo, &express, &[]).passed());

    fs::write(&notes, "different formatting").unwrap();
    let failed = lane.run_in(&lane.repo, &express, &[]);
    assert_eq!(failed.ran.len(), 1);
    let (command, output) = failed.failure.unwrap();
    assert_eq!(command, format);
    assert!(output.contains("different formatting"), "{output}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_failed_non_build_command_reports_its_output_before_admitting_a_build() {
    let command = "git show no-such-file";
    let (root, mut lane, _) = lane("non-build-failure", &[command, "git --version"]);
    let space = Arc::new(BuildSpace::default());
    lane.builds = Some(space.clone());
    let mut express = section(&lane);
    express.non_build_commands = vec![command.to_owned()];

    let run = lane.run_in(&lane.repo, &express, &[]);
    let (failed, output) = run.failure.unwrap();
    assert_eq!(failed, command);
    assert!(output.contains("no-such-file"), "{output}");
    assert_eq!(run.ran.len(), 1);
    assert!(space.0.lock().unwrap().is_empty());
    assert!(!lane.repo.join("tool/target").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_repair_sequence_prepares_the_build_outputs_once_per_run_that_builds() {
    use ignite_core::protocol::host::ExpressBuildStage::{Failed, Passed, Prepare};

    // A formatting check, a lint and a test run, each of which fails while its file says so.
    let format = "git diff --no-index --exit-code good.txt format.txt";
    let lint = "git diff --no-index --exit-code good.txt lint.txt";
    let test = "git diff --no-index --exit-code good.txt test.txt";
    let (root, mut lane, _) = lane("repair-sequence", &[format, lint, test]);
    let space = Arc::new(BuildSpace::default());
    lane.builds = Some(space.clone());
    let mut express = section(&lane);
    express.non_build_commands = vec![format.to_owned()];
    let write =
        |file: &str, text: &str| fs::write(lane.repo.join("tool").join(file), text).unwrap();
    for file in ["good.txt", "format.txt", "lint.txt", "test.txt"] {
        write(file, "good");
    }
    let attempt = |ran: usize, failed: Option<&str>| {
        let run = lane.run_in(&lane.repo, &express, &[]);
        assert_eq!(run.ran.len(), ran, "{run:?}");
        assert_eq!(run.failure.as_ref().map(|(c, _)| c.as_str()), failed);
        if let Some((_, output)) = &run.failure {
            assert!(output.contains("broken"), "{output}");
        }
        std::mem::take(&mut *space.0.lock().unwrap())
    };

    write("format.txt", "broken");
    assert_eq!(attempt(1, Some(format)), []);
    write("format.txt", "good");
    write("lint.txt", "broken");
    assert_eq!(attempt(2, Some(lint)), [Prepare, Failed]);
    write("lint.txt", "good");
    write("test.txt", "broken");
    assert_eq!(attempt(3, Some(test)), [Prepare, Failed]);
    write("test.txt", "good");
    assert_eq!(attempt(3, None), [Prepare, Passed]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_formatting_edit_can_reuse_an_older_build_but_never_a_failure() {
    let format = "git hash-object notes.md";
    let compiler = "git compile";
    let (root, mut lane, _) = lane("older-build", &[format, compiler]);
    // Git runs aliases from the repository root. Count even a launch that fails.
    git(
        &lane.repo,
        &[
            "config",
            "alias.compile",
            "!echo launch >>tool/target/launches && git diff --no-index --exit-code tool/lib.txt tool/expected",
        ],
    );
    let clock = Arc::new(ignite_core::fakes::FakeClock::new(
        ignite_core::time::Timestamp::parse("2026-12-28T08:00:00Z").unwrap(),
    ));
    remembering(&mut lane, &clock);
    let mut express = section(&lane);
    express.non_build_commands = vec![format.to_owned()];
    express.inert = vec!["tool/notes.md".to_owned()];
    let tool = lane.repo.join("tool");
    let launches = || {
        fs::read_to_string(tool.join("target/launches"))
            .unwrap()
            .lines()
            .count()
    };
    let run = |source: &str, expected: &str, notes: &str| {
        clock.advance(1.0);
        fs::write(tool.join("lib.txt"), source).unwrap();
        fs::write(tool.join("expected"), expected).unwrap();
        fs::write(tool.join("notes.md"), notes).unwrap();
        lane.run_in(&lane.repo, &express, &own())
    };

    assert!(run("one", "one", "draft").passed());
    assert_eq!(launches(), 1);
    assert!(run("two", "two", "draft").passed());
    assert_eq!(launches(), 2);
    for notes in ["draft", "edited"] {
        let failed = run("bad", "two", notes);
        assert_eq!(failed.failure.unwrap().0, compiler);
    }
    assert_eq!(launches(), 4);
    let restored = run("one", "one", "edited");
    assert!(restored.passed(), "{restored:?}");
    assert_eq!(launches(), 4);
    assert_eq!(restored.reused_builds, 1);
    assert_eq!(restored.ran.len(), 1);
    assert_eq!(restored.ran[0].0, format);
    fs::remove_dir_all(root).unwrap();
}
