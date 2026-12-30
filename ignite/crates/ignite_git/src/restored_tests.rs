use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A repository whose `main` landed a feature, then had it reverted, as a tip round does.
struct Repo {
    dir: PathBuf,
    feature: Commit,
    revert: Commit,
}

impl Repo {
    fn new(name: &str) -> Repo {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("ignite-restored-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "--quiet", "-b", "main"]);
        let mut repo = Repo {
            dir,
            feature: Commit::new("0000000").unwrap(),
            revert: Commit::new("0000000").unwrap(),
        };
        repo.commit("src/a.rs", "fn a() {}\n", "base");
        repo.feature = repo.commit("src/a.rs", "fn a() {}\nfn swap() {}\n", "feat: swap");
        git(&repo.dir, &["revert", "--no-edit", repo.feature.as_str()]);
        repo.revert = repo.head();
        repo
    }

    fn commit(&self, file: &str, text: &str, subject: &str) -> Commit {
        let path = self.dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        git(&self.dir, &["add", "-A"]);
        git(&self.dir, &["commit", "--quiet", "-m", subject]);
        self.head()
    }

    fn head(&self) -> Commit {
        Commit::new(git(&self.dir, &["rev-parse", "HEAD"])).unwrap()
    }

    fn restores(&self, base: &Commit, landed: &[Commit]) -> bool {
        restores(&self.dir, base, &self.head(), &self.revert, landed).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A reopened ticket once landed only the one-line fix for the check that failed, and the
/// feature it was reverted for stayed off the branch.
#[test]
fn a_fix_alone_does_not_restore_the_reverted_change() {
    let repo = Repo::new("fix-alone");
    let base = repo.head();
    repo.commit("src/b.rs", "use std::path::Path;\n", "fix: import Path");
    assert!(!repo.restores(&base, &[]));
}

#[test]
fn a_revert_of_the_revert_restores_it_even_when_the_fix_changes_the_same_lines() {
    let repo = Repo::new("revert-of-revert");
    let base = repo.head();
    git(&repo.dir, &["revert", "--no-edit", repo.revert.as_str()]);
    repo.commit("src/a.rs", "fn a() {}\nfn swap(x: u8) {}\n", "fix: swap");
    assert!(repo.restores(&base, &[]));
}

#[test]
fn work_applied_again_by_hand_restores_it() {
    let repo = Repo::new("by-hand");
    let base = repo.head();
    repo.commit("src/a.rs", "fn a() {}\nfn swap() {}\n", "feat: swap, again");
    repo.commit("src/b.rs", "fix\n", "fix: the build");
    assert!(repo.restores(&base, &[]));
}

#[test]
fn a_range_revert_is_restored_by_picking_this_tickets_commits_with_their_origin() {
    let repo = Repo::new("range");
    let base = repo.head();
    repo.commit("src/c.rs", "other\n", "fix: unrelated");
    assert!(!repo.restores(&base, std::slice::from_ref(&repo.feature)));
    git(&repo.dir, &["cherry-pick", "-x", repo.feature.as_str()]);
    assert!(repo.restores(&base, std::slice::from_ref(&repo.feature)));
}

#[test]
fn an_abbreviated_commit_in_the_message_names_the_revert() {
    let revert = Commit::new("abcdef0123456789abcdef0123456789abcdef01").unwrap();
    assert!(marks(
        "This reverts commit abcdef0123.",
        "This reverts commit ",
        &revert
    ));
    assert!(!marks(
        "This reverts commit abcdef.",
        "This reverts commit ",
        &revert
    ));
    assert!(!marks(
        "This reverts commit 1234567.",
        "This reverts commit ",
        &revert
    ));
}

#[test]
fn a_change_and_its_later_fix_are_each_looked_for() {
    let repo = Repo::new("first-missing");
    let feature = repo.commit("src/a.rs", "fn a() {}\nfn swap() {}\n", "feat: swap");
    let fix = repo.commit("src/a.rs", "fn a() {}\nfn swap(x: u8) {}\n", "fix: swap");
    let both = [feature.clone(), fix.clone()];
    let missing = |commits: &[Commit]| first_missing(&repo.dir, &repo.head(), commits).unwrap();
    repo.commit("src/b.rs", "fn b() {}\n", "feat: b");
    assert_eq!(missing(&both), None);
    // The feature alone is not on the branch as it landed, because the fix rewrote its line.
    assert_eq!(missing(&both[..1]), Some(feature.clone()));
    // Removing the fix leaves the feature, and removing the feature leaves neither.
    repo.commit("src/a.rs", "fn a() {}\nfn swap() {}\n", "revert: fix");
    assert_eq!(missing(&both), Some(fix.clone()));
    assert_eq!(missing(&both[..1]), None);
    repo.commit("src/a.rs", "fn a() {}\n", "revert: swap");
    assert_eq!(missing(&both[..1]), Some(feature));
}
