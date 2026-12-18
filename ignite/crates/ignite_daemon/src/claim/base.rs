//! The commit a new ticket tree starts at.
//!
//! New work starts at the `staging` tip, which holds every landing, including each dependency's.
//! A landing can reach `staging` and fail to compile there; a tip round finds that with the build
//! checks it runs first, and `[revert] broken_build` removes the landing that caused it. A release
//! repair starts at the head of the active train that owns it instead.

use ignite_core::ids::Commit;
use ignite_core::protocol::tickets::{RepairTarget, TicketDetail};
use ignite_core::traits::{Error, Result};

use crate::server::Context;

/// How a start commit was chosen, which the brief's `tree` line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum How {
    /// The tip of this branch (`staging`, or the train for a release repair).
    Branch(String),
}

impl How {
    /// The brief's text after `at`, for a tree based at `commit`.
    pub fn phrase(&self, commit: &Commit) -> String {
        let short = &commit.as_str()[..commit.as_str().len().min(7)];
        match self {
            How::Branch(branch) => format!("{branch} {short}"),
        }
    }
}

/// The commit a tree starts at and how it was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    pub commit: Commit,
    pub how: How,
}

/// The `staging` tip and the branch's name. `Landing::sync` rebases onto it.
pub fn staging_tip(ctx: &Context) -> Result<(Commit, String)> {
    let staging = &ctx.config.repository.staging;
    Ok((ctx.git.tip(staging)?, staging.clone()))
}

/// Use the remote read to refresh the tracking ref that scopes the gate. An
/// unfinished push must be reconciled with the hub before a tree uses it.
pub(crate) fn train_base(
    ctx: &Context,
    target: &ignite_core::protocol::hub::TrainRepairTarget,
) -> Result<(Commit, String)> {
    let name = ctx
        .config
        .repository
        .train
        .as_ref()
        .filter(|_| ctx.config.effective_train().is_some())
        .ok_or_else(|| Error::Conflict("Train repairs are disabled on this machine".into()))?;
    let head = ctx.git.tip(name)?;
    if head != target.pin.head {
        return Err(Error::Conflict(
            "The train ref and hub disagree on the head".into(),
        ));
    }
    Ok((head, name.clone()))
}

/// Where the tree of `detail`'s ticket starts: the train's head for an active release repair,
/// otherwise the `staging` tip.
pub fn choose(ctx: &Context, detail: Option<&TicketDetail>) -> Result<Base> {
    match detail.map(|d| &d.repair_target) {
        Some(RepairTarget::Inactive) => Err(Error::Conflict(
            "The release repair is no longer active".into(),
        )),
        Some(RepairTarget::Active(target)) => {
            let mut current = ctx.clone();
            crate::manifests::refresh_tip_policy(&mut current);
            let (commit, branch) = train_base(&current, target)?;
            Ok(Base {
                commit,
                how: How::Branch(branch),
            })
        }
        _ => {
            let (commit, branch) = staging_tip(ctx)?;
            Ok(Base {
                commit,
                how: How::Branch(branch),
            })
        }
    }
}
