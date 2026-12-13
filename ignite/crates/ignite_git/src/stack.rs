//! An asynchronous gate owns another checkout. Never reset or clean
//! the worker's checkout, even after a refused landing or failed rebase.
use crate::{cmd, refs, save};
use ignite_core::{
    ids::Commit,
    traits::{Error, Result},
};
use std::path::Path;

pub fn clean(path: &Path, branch: &str) -> Result<Commit> {
    if crate::rebase::in_progress(path)? {
        return Err(Error::Conflict("An existing rebase is still in progress. Finish it or restore that branch with git rebase --abort before running ignite sync.".to_owned()));
    }
    if refs::branch(path)?.as_deref() != Some(branch) {
        return Err(Error::Conflict(format!(
            "Switch back to {branch} in the ticket tree"
        )));
    }
    if !save::uncommitted(path)?.is_empty() {
        return Err(Error::Conflict(format!(
            "Edits on {branch} are untouched. Commit them before continuing this stack."
        )));
    }
    refs::head(path)
}

pub fn start(path: &Path, parent: &str, child: &str, at: &Commit) -> Result<()> {
    if clean(path, parent)? != *at {
        return Err(Error::Conflict("The parent changed before checkout".into()));
    }
    cmd::run(path, ["switch", "--no-guess", "-c", child, at.as_str()])?;
    Ok(())
}

pub fn resume(path: &Path, current: &str, target: &str) -> Result<()> {
    clean(path, current)?;
    if current != target {
        cmd::run(path, ["switch", "--no-guess", target])?;
    }
    Ok(())
}

pub fn replay(path: &Path, branch: &str, original: &Commit, published: &Commit) -> Result<()> {
    let at = clean(path, branch)?;
    if refs::is_ancestor(path, published, &at)? {
        return Ok(());
    }
    if !refs::is_ancestor(path, original, &at)? {
        return Err(Error::Conflict(
            "The child no longer contains its original parent".into(),
        ));
    }
    let saved = format!("refs/ignite/stack-backups/{branch}/{at}");
    let empty = "0".repeat(at.as_str().len());
    if let Err(error) = cmd::run(path, ["update-ref", &saved, at.as_str(), &empty]) {
        let actual = cmd::run(path, ["rev-parse", "--verify", &saved])?;
        if actual.trim() != at.as_str() {
            return Err(error);
        }
    }
    let result = cmd::run(
        path,
        [
            "-c",
            "rebase.updateRefs=false",
            "-c",
            "rebase.autoSquash=false",
            "rebase",
            "--no-autostash",
            "--reapply-cherry-picks",
            "--empty=ask",
            "--onto",
            published.as_str(),
            original.as_str(),
        ],
    );
    match result {
        Ok(_) => Ok(()),
        Err(e) if crate::rebase::in_progress(path)? => Err(Error::Conflict(format!(
            "Replaying {branch} stopped. {e}\nThe original child is saved at {saved}. Resolve the files and use git rebase --continue, use git rebase --skip only for changes already present, or restore {branch} with git rebase --abort. Then run ignite sync."
        ))),
        Err(e) => Err(e),
    }
}
