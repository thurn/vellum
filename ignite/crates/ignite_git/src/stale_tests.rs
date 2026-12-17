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

/// A repository whose `main` holds a base and then two fixes from other tickets, each with
/// its test, as the tip a stale session committed onto.
struct Repo {
    dir: PathBuf,
    before_fixes: Commit,
    first_fix: Commit,
    second_fix: Commit,
}

impl Repo {
    fn new(name: &str) -> Repo {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("ignite-stale-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "--quiet", "-b", "main"]);
        let mut repo = Repo {
            dir,
            before_fixes: Commit::new("0000000").unwrap(),
            first_fix: Commit::new("0000000").unwrap(),
            second_fix: Commit::new("0000000").unwrap(),
        };
        repo.write("src/view.rs", "fn label() -> &str { \"A\" }\n");
        repo.write("data/seeds.json", "[1]\n");
        repo.before_fixes = repo.commit("base");
        repo.write("src/view.rs", "fn label() -> Icon { Icon::A }\n");
        repo.write("src/icons.rs", "pub enum Icon { A }\n");
        repo.first_fix = repo.commit("fix: show icons");
        repo.write("src/pay.rs", "fn payable() -> bool { true }\n");
        repo.write("tests/pay.rs", "#[test] fn pays() {}\n");
        repo.second_fix = repo.commit("fix: payability");
        repo
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn commit(&self, message: &str) -> Commit {
        git(&self.dir, &["add", "-A"]);
        git(
            &self.dir,
            &["commit", "--quiet", "--allow-empty", "-m", message],
        );
        self.head()
    }

    fn head(&self) -> Commit {
        Commit::new(git(&self.dir, &["rev-parse", "HEAD"])).unwrap()
    }

    /// Commits the files as they were at `at` on top of the tip, plus a new seed: what a
    /// session whose files fell behind its branch commits.
    fn commit_stale_from(&self, at: &Commit, message: &str) -> Commit {
        git(&self.dir, &["read-tree", "--reset", "-u", at.as_str()]);
        self.write("data/seeds.json", "[1, 2]\n");
        self.commit(message)
    }

    fn undone(&self, base: &Commit) -> Vec<(String, Commit)> {
        undone(&self.dir, base, &self.head())
            .unwrap()
            .into_iter()
            .map(|u| (u.path, u.commit))
            .collect()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A landing titled as adding seeds once also put back every file two earlier fixes had
/// changed, deleting their new files and tests, and nothing showed it.
#[test]
fn a_commit_of_stale_files_names_each_fix_it_undoes() {
    let repo = Repo::new("stale");
    let base = repo.head();
    repo.commit_stale_from(&repo.before_fixes, "test: add a seed");
    let first = repo.first_fix.clone();
    let second = repo.second_fix.clone();
    assert_eq!(
        repo.undone(&base),
        vec![
            ("src/icons.rs".to_owned(), first.clone()),
            ("src/pay.rs".to_owned(), second.clone()),
            ("src/view.rs".to_owned(), first),
            ("tests/pay.rs".to_owned(), second),
        ]
    );
}

#[test]
fn an_ordinary_change_undoes_nothing() {
    let repo = Repo::new("ordinary");
    let base = repo.head();
    repo.write("src/view.rs", "fn label() -> Icon { Icon::B }\n");
    repo.write("data/seeds.json", "[1, 2]\n");
    repo.commit("fix: another icon");
    assert!(repo.undone(&base).is_empty());
}

#[test]
fn an_undoes_line_acknowledges_the_commit_it_names() {
    let repo = Repo::new("acknowledged");
    let base = repo.head();
    let first = repo.first_fix.as_str()[..10].to_owned();
    repo.commit_stale_from(
        &repo.before_fixes,
        &format!("fix: drop icons\n\nUndoes: {first}"),
    );
    let second = repo.second_fix.clone();
    assert_eq!(
        repo.undone(&base),
        vec![
            ("src/pay.rs".to_owned(), second.clone()),
            ("tests/pay.rs".to_owned(), second),
        ]
    );
}

#[test]
fn a_git_revert_undoes_nothing_unacknowledged() {
    let repo = Repo::new("revert");
    let base = repo.head();
    git(
        &repo.dir,
        &["revert", "--no-edit", repo.second_fix.as_str()],
    );
    assert!(repo.undone(&base).is_empty());
}

/// Landing reverted work again puts its files back to before the revert, which is the point.
#[test]
fn applying_reverted_work_again_undoes_nothing() {
    let repo = Repo::new("reland");
    git(
        &repo.dir,
        &["revert", "--no-edit", repo.second_fix.as_str()],
    );
    let base = repo.head();
    git(&repo.dir, &["cherry-pick", repo.second_fix.as_str()]);
    assert!(repo.undone(&base).is_empty());
}

#[test]
fn a_landing_titled_as_a_revert_undoes_nothing_unacknowledged() {
    let repo = Repo::new("titled-revert");
    let base = repo.head();
    repo.commit_stale_from(&repo.first_fix, "revert: fix: payability");
    assert!(repo.undone(&base).is_empty());
}
