//! `host-build`: makes a product current in a tree with the daemon's build manager
//! (`Builds::ensure_for`), which joins a build already running for the same product.
//! `host-selected` asks the same manager which packages that build would select
//! (`Builds::selected`) and never waits for a build.
//!
//! A new request ID gets a thread of its own that asks the build manager, inside the verb
//! process's activity, so the build is charged and stopped as one a verb on the daemon's own
//! thread starts. If the verb process finishes before a build returns, or says that it no longer
//! waits for it (`host-leave-build`), the build gives up its wait or ends its command before
//! releasing the reservation, unless another request waits for it. The call answers `waiting`
//! after [`Timing::block`](super::Timing::block), and a repeated call waits for the same
//! thread. A verb run again in a new process reuses the request IDs of the process that died, so
//! a call with a known ID and another order starts its own build. After a restart the build manager joins a build still running in its supervisor or
//! finds the product current, so nothing is built twice.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::thread::ThreadId;
use std::time::Instant;

use ignite_core::protocol::host::{
    Build, BuildReply, ExpressBuild, RequestId, Selected, SelectedReply,
};
use ignite_core::traits::{BuildFor, Builds, Error, Result};

use super::{Host, Pending};
use crate::handles::lock;
use crate::server::Context;
use crate::steps::Activity;
use crate::steps::leave::{self, Leave};
use crate::steps::waited::BUILDING_PREFIX;

// A repeated call may reuse only its own result. The request ID covers
// polling, while the full request identifies the tree, product and scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Order {
    Build(Build),
    Express(ExpressBuild),
}
pub(super) struct PendingBuild {
    order: Order,
    pub(super) result: Arc<Pending<Result<BuildReply>>>,
    activity: Weak<Activity>,
    /// Raised once the verb process no longer waits for the build.
    left: Leave,
    thread: ThreadId,
}

impl Host {
    pub(super) fn build(self: &Arc<Self>, ctx: &Context, call: Build) -> Result<BuildReply> {
        let handle = call.handle.clone();
        let id = call.request_id.clone();
        let what = format!("{BUILDING_PREFIX}{} in {}", call.product, call.tree);
        self.build_call(
            ctx,
            &handle,
            &id,
            what,
            &Order::Build(call.clone()),
            move |builds| {
                if let Some(crates) = call.count_crates {
                    return Ok(builds.counted(&call.tree, &call.product, &crates)?.into());
                }
                let who = BuildFor::from(call.who);
                let _programs = call.next_program.map(|other| {
                    let requests = [
                        (call.product.clone(), Vec::new(), who.clone()),
                        (other, Vec::new(), who.clone()),
                    ];
                    builds.stage_pending(&call.tree, &requests)
                });
                let result = if !call.test_targets.is_empty() {
                    builds.ensure_tests(
                        &call.tree,
                        &call.product,
                        &call.packages,
                        &call.test_targets,
                        &who,
                    )
                } else if call.next_packages.is_empty() {
                    builds.ensure_for(&call.tree, &call.product, &call.packages, &who)
                } else {
                    builds.ensure_pair(
                        &call.tree,
                        &call.product,
                        &call.packages,
                        &call.next_packages,
                        &who,
                    )
                };
                Ok(result.into())
            },
        )
    }

    pub(super) fn express_build(
        self: &Arc<Self>,
        ctx: &Context,
        call: ExpressBuild,
    ) -> Result<BuildReply> {
        let handle = call.handle.clone();
        let id = call.request_id.clone();
        self.build_call(
            ctx,
            &handle,
            &id,
            "preparing express build outputs".to_owned(),
            &Order::Express(call.clone()),
            move |builds| {
                builds.express_build(&call.tree, &call.output, call.stage)?;
                Ok(BuildReply::Current)
            },
        )
    }

    /// `host-selected`: what the build manager selects for the packages asked
    /// ([`Builds::selected`](ignite_core::traits::Builds::selected)).
    pub(super) fn selected(&self, call: &Selected) -> SelectedReply {
        SelectedReply {
            current: call.verify_inputs
                && self
                    .builds
                    .current(&call.tree, &call.product, &call.packages),
            packages: self
                .builds
                .selected(&call.tree, &call.product, &call.packages),
        }
    }

    /// `host-leave-build`: ends the build of the call `id`, unless another request waits for it.
    pub(super) fn leave_build(&self, id: &RequestId) {
        if let Some(pending) = lock(&self.built).get(id) {
            pending.left.store(true, Ordering::SeqCst);
        }
    }

    /// A repeated call gets its own build's answer, however long the reply was delayed.
    fn build_call(
        self: &Arc<Self>,
        ctx: &Context,
        handle: &ignite_core::ids::Handle,
        id: &RequestId,
        what: String,
        order: &Order,
        work: impl FnOnce(&dyn Builds) -> Result<BuildReply> + Send + 'static,
    ) -> Result<BuildReply> {
        if id.handle() != handle {
            return Err(Error::Invalid(format!(
                "request {id} is not one of {handle}"
            )));
        }
        let pending = self.pending_build(ctx, handle, id, order.clone(), work)?;
        match pending.result.wait(self.timing.block) {
            Some(reply) => reply,
            None => Ok(BuildReply::Waiting {
                what: pending
                    .activity
                    .upgrade()
                    .and_then(|activity| activity.thread_wait(pending.thread))
                    .unwrap_or(what),
            }),
        }
    }

    fn pending_build(
        self: &Arc<Self>,
        ctx: &Context,
        handle: &ignite_core::ids::Handle,
        id: &RequestId,
        order: Order,
        work: impl FnOnce(&dyn Builds) -> Result<BuildReply> + Send + 'static,
    ) -> Result<Arc<PendingBuild>> {
        let mut built = lock(&self.built);
        built.retain(|_, pending| !pending.result.stale());
        if let Some(pending) = built.get(id).filter(|pending| pending.order == order) {
            return Ok(pending.clone());
        }
        let activity = self.running(ctx, handle)?;
        let result = Pending::new(Instant::now());
        let owner = Arc::downgrade(&activity);
        let builds = self.builds.clone();
        let settled = result.clone();
        let left = Leave::default();
        let leaves = left.clone();
        let thread = format!("ignite-host-build-{id}");
        let spawned = std::thread::Builder::new().name(thread).spawn(move || {
            let _entered = activity.enter();
            let _left = leave::enter(&[leaves]);
            settled.settle(work(builds.as_ref()));
        });
        let thread = spawned
            .map_err(|error| Error::Io(format!("cannot start a build thread: {error}")))?
            .thread()
            .id();
        let pending = Arc::new(PendingBuild {
            order,
            result,
            activity: owner,
            left,
            thread,
        });
        built.insert(id.clone(), pending.clone());
        Ok(pending)
    }
}
