//! A build that waits for cores leaves its outputs to other commands meanwhile.
//!
//! A build reserves its output directories and locks them before it asks for cores, and once held
//! both through the whole wait for them, although it had not written anything yet. On a busy
//! machine that wait takes minutes. Another build of the tree that shared only the directory of
//! compiled crates, or a check that read the finished programs, then waited behind a command that
//! was not using them, and asked for cores of its own only after that.
//!
//! Now the build stands aside (`output_locks`) while it is queued. When its cores come it takes
//! its outputs back before it starts. If another command has them by then, the build gives the
//! cores back, waits for the outputs and asks again from its first place in the queue. So it
//! never holds cores while it waits for outputs, nor outputs while it waits for cores.
//!
//! A build that ran meanwhile can have made this one's product too. The command then does not
//! start, and its cores go back at once.

use std::cell::RefCell;

use ignite_core::traits::{BuildResult, Yields};

use super::flight::{FlightGuard, Turn};
use super::output_locks::OutputLocks;
use super::pending::Late;
use super::room::PreparedBuild;
use super::{BuildManager, NOT_STARTED, Plan, lock, programs};

/// The outputs of one build, for the launcher that queues its command.
pub(super) struct Queued<'a, 'g> {
    manager: &'a BuildManager,
    plan: &'a Plan,
    guard: &'a FlightGuard<'g>,
    prepared: RefCell<&'a mut Option<PreparedBuild>>,
    /// `None` while the build stands aside.
    outputs: RefCell<&'a mut Option<OutputLocks>>,
    late: Option<&'a Late<'a>>,
    stopped: &'a dyn Fn() -> bool,
    /// The build's result when its command is not to run: why it cannot have its outputs back,
    /// or that another build made its product meanwhile.
    ended: RefCell<Option<BuildResult>>,
}

impl<'a, 'g> Queued<'a, 'g> {
    pub(super) fn new(
        manager: &'a BuildManager,
        plan: &'a Plan,
        guard: &'a FlightGuard<'g>,
        prepared: &'a mut Option<PreparedBuild>,
        outputs: &'a mut Option<OutputLocks>,
        late: Option<&'a Late<'a>>,
        stopped: &'a dyn Fn() -> bool,
    ) -> Self {
        Self {
            manager,
            plan,
            guard,
            prepared: RefCell::new(prepared),
            outputs: RefCell::new(outputs),
            late,
            stopped,
            ended: RefCell::new(None),
        }
    }

    /// The build's result when its command never started. Another command may have the outputs
    /// then, so nothing may be concluded about them.
    pub(super) fn not_started(&self) -> Option<BuildResult> {
        if let Some(ended) = self.ended.take() {
            return Some(ended);
        }
        let aside = self.outputs.borrow().is_none();
        aside.then(|| self.manager.stopped_waiting(self.plan, None))
    }

    /// What `run_reserved` and `repair` did to the outputs before the build stood aside, again
    /// for what another command left in them.
    fn make_ready(&self) -> Result<(), BuildResult> {
        BuildManager::clear_unfinished(self.plan, self.outputs.borrow().as_ref());
        programs::before_build(self.plan).map_err(|error| {
            let product = &self.plan.request.product;
            self.manager
                .failure(product, &format!("{NOT_STARTED}{error}"))
        })
    }

    fn reserve_again(&self) -> Result<(), BuildResult> {
        let (manager, plan) = (self.manager, self.plan);
        let mut prepared = self.prepared.borrow_mut();
        // The command that has the outputs may need the room or the tree to itself for a cleanup.
        **prepared = None;
        self.guard.stand_aside();
        manager.wait_for_turn(plan, self.guard, self.stopped)?;
        **prepared = manager.prepare_or_defer(plan, self.guard, self.stopped)?;
        let locks = manager.writer(plan, self.guard, &mut prepared, self.stopped)?;
        **self.outputs.borrow_mut() = locks;
        self.make_ready()
    }
}

impl Yields for Queued<'_, '_> {
    fn give_up(&self) {
        // The locks go first, so that a build woken by the flight finds the outputs free.
        if self.outputs.borrow_mut().take().is_some() {
            self.guard.lend_outputs();
        }
    }

    fn take_back(&self) -> bool {
        if self.manager.made_while_aside(self.plan, self.guard) {
            *self.ended.borrow_mut() = Some(BuildResult::Current);
            return false;
        }
        if !matches!(self.guard.take_turn(self.plan), Turn::Ours) {
            return false;
        }
        let taken = self.manager.try_plan(self.plan, self.guard);
        // An error is met again, and reported, by `wait_for_turn`.
        let Ok(Some(locks)) = taken else {
            return false;
        };
        **self.outputs.borrow_mut() = Some(locks);
        self.make_ready()
            .map_err(|ended| *self.ended.borrow_mut() = Some(ended))
            .is_ok()
    }

    fn wait_for_turn(&self) -> bool {
        if self.ended.borrow().is_some() {
            return false;
        }
        self.reserve_again()
            .map_err(|ended| *self.ended.borrow_mut() = Some(ended))
            .is_ok()
    }

    fn arguments(&self) -> Option<Vec<String>> {
        self.late?.collect(self.manager, self.plan)
    }
}

impl FlightGuard<'_> {
    /// Lets other commands have the reserved outputs while the build waits for cores. It keeps
    /// its room on the disk, unlike [`FlightGuard::stand_aside`], because it may start at any
    /// moment.
    fn lend_outputs(&self) {
        let state = lock(&self.manager.state);
        self.flight.lend();
        drop(state);
        self.manager.ended.notify_all();
    }
}
