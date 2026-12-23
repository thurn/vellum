//! Plays a nightly batch's failures again at the newest verified commit before they are
//! reported, so that the hub files no ticket for a fault a later landing already removed.
//!
//! A cloud nightly batch runs at the commit the hub gave it, and on 2026-12-14 and 2026-12-18
//! its findings reached the hub 77 to 141 landed commits behind `master`. Workers claimed each
//! ticket within minutes, replayed the seed at the newest commit, saw it pass and closed the
//! ticket with nothing to land. The replay here is the one each of those workers ran, done once
//! by the machine that already has the family's build, and the hub drops a finding that passes
//! (`ignite_hub`'s `upkeep::explore::report`).

use std::path::Path;

use ignite_core::explore::Assignment;
use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{ExplorationFind, Recheck};
use ignite_core::traits::Result;

use super::costs::Costs;
use super::meter::Meter;
use super::play::Queue;
use crate::cloud_trees::NightlyCheckout;
use crate::idle::Idle;
use crate::idle::state::NewCheck;
use crate::server::Context;

impl Idle {
    /// When `master` has moved past the batch's commit, plays each of `finds` again at the new
    /// `master` and records the outcome in its `recheck`. A find that could not be played again
    /// (no free tree, a failed build, a run cut short) keeps no recheck and is filed as before.
    pub(super) fn recheck(
        &self,
        ctx: &Context,
        job: &Assignment,
        checkout: Option<&mut NightlyCheckout<'_>>,
        meter: &Meter,
        finds: &mut [ExplorationFind],
    ) -> Result<()> {
        if finds.is_empty() || job.omitted.is_some() || job.matrix.is_some() {
            return Ok(());
        }
        let green = ctx.git.tip(&ctx.config.repository.master)?;
        if green == job.commit {
            return Ok(());
        }
        ctx.git.fetch_commit(&green)?;
        crate::steps::step(format!(
            "playing {} failing {} checks again at {green}",
            finds.len(),
            job.family
        ));
        if let Some(checkout) = checkout {
            return checkout.on_master(&green, true, |tree, path| {
                self.replay_at(ctx, job, &green, tree, path, meter, finds)
                    .map(|_| ())
            });
        }
        let Some((tree, path)) = self.host.lease_preemptible(&green)? else {
            return Ok(());
        };
        let built = self.replay_at(ctx, job, &green, &tree, &path, meter, finds);
        let released = self
            .host
            .release(&tree, matches!(built, Ok(true)).then_some(&green));
        built?;
        released
    }

    /// Builds the family at `green` in `tree` and plays `finds` there. True if the family's
    /// products were made current.
    #[allow(clippy::too_many_arguments)]
    fn replay_at(
        &self,
        ctx: &Context,
        job: &Assignment,
        green: &Commit,
        tree: &TreeId,
        path: &Path,
        meter: &Meter,
        finds: &mut [ExplorationFind],
    ) -> Result<bool> {
        let family = self.audit_family(ctx, path, &job.family)?;
        self.rerun
            .prepare_audit(ctx, tree, &job.family, &family.needs)?;
        if self.freshen(ctx, &family, tree, path, meter)?.is_some() {
            return Ok(false);
        }
        let checks: Vec<NewCheck> = finds
            .iter()
            .map(|find| NewCheck {
                check: find.check.clone(),
                digest: None,
                inputs: Vec::new(),
            })
            .collect();
        // As many commands at once as the batch itself ran: one command replayed every failure
        // of a `fuzz` batch, minutes each, one after another while the other cores were idle.
        let parallel = self.parallel(job) as usize;
        let shape = self.batch_shape(&family, parallel, checks.len(), meter);
        // The batch left room for these replays in its allowance, but not for each to take as long
        // as the longest: a quarter of what is left would stop one that passes too soon to say so.
        meter.set_parallel(1);
        let queue = Queue::new(checks, &shape, Costs::default());
        let groups = queue.play(
            shape.workers,
            &|_| f64::INFINITY,
            &Vec::new,
            |index, slice| self.run_slice(ctx, job, &family, tree, path, index, slice, shape.cores),
        );
        let (played, failing): (Vec<_>, Vec<_>) = groups.into_iter().flatten().unzip();
        let (played, failing) = (played.concat(), failing.concat());
        for find in finds {
            if !played.iter().any(|check| check.check == find.check) {
                continue;
            }
            let failed = failing.iter().any(|again| again.check == find.check);
            find.recheck = Some(Recheck {
                commit: green.clone(),
                outcome: if failed { Outcome::Fail } else { Outcome::Pass },
            });
        }
        Ok(true)
    }
}
