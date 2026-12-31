//! Join a running build or reserve its outputs before asking for space and running it.

use std::cell::RefCell;
use std::path::{Component, Path};
use std::sync::{Arc, PoisonError};

use ignite_core::manifest::ProgramScope;
use ignite_core::traits::BuildResult;

use super::flight::{FlightGuard, STOP_RECHECK, is_prebuild};
use super::growth::FlightKey;
use super::pending::Late;
use super::{BuildManager, Flight, Plan, Request, State, Usage, lock, programs};
use crate::steps::waited::{BuildWait, waiting_with_progress};
use crate::steps::{Activity, Kind, Waiting};

impl State {
    /// Whether another tree holds programs built from `plan`'s exact inputs that it may take. A
    /// wait for this to change reads no file.
    pub(super) fn held_elsewhere(&self, plan: &Plan) -> bool {
        plan.product.program_scope == ProgramScope::Machine
            && self.held.iter().any(|(other, hash)| {
                *hash == plan.hash
                    && other.product == plan.request.product
                    && other.tree != plan.request.tree
            })
    }

    /// The answer to `plan` without a build: its product is held at these inputs, or its build
    /// failed at them and the request is not to `retry_failure`.
    fn known_result(&self, plan: &Plan, retry_failure: bool) -> Option<BuildResult> {
        if self.held.get(&plan.request) == Some(&plan.hash) {
            return Some(BuildResult::Current);
        }
        let (hash, output) = self.failed.get(&plan.request)?;
        // Nothing ran for this request, so it reports no usage.
        (*hash == plan.hash && !retry_failure).then(|| BuildResult::Failed {
            output: output.clone(),
            usage: Usage::default(),
        })
    }

    /// The build in `plan`'s tree that it has to wait for, because they share an output.
    ///
    /// A build that waits for readers lets a build go first that can start now. One of its own
    /// product waits, so that the two can still become one command, and so does a build that
    /// is only `guessing` at what the tree will need.
    ///
    /// A sibling program also waits for a build that has yet to start, which then makes both.
    fn output_blocker(
        &self,
        plan: &Plan,
        guessing: bool,
        retry: bool,
    ) -> Option<(&FlightKey, &Arc<Flight>)> {
        let outputs = &plan.product.outputs;
        let goes_first = |held: &Request, flight: &Flight| {
            flight.stands_aside()
                && !guessing
                && held.product != plan.request.product
                && !flight
                    .program
                    .as_ref()
                    .is_some_and(|program| program.takes_in(plan, retry))
                && self.outputs_free(&plan.path, outputs)
        };
        self.flights.iter().find(|((held, _), flight)| {
            held.tree == plan.request.tree && flight.overlaps(outputs) && !goes_first(held, flight)
        })
    }

    /// Stops a speculative build in `plan`'s tree that holds up `plan`'s build.
    fn stop_guess(&self, plan: &Plan, blocker: Option<&FlightKey>) {
        if let Some(key) = blocker
            && let Some(flight) = self.flights.get(key)
        {
            flight.stop_guess(&key.0, &plan.request);
        }
    }
}

enum Left {
    Nothing,
    Part(Box<Plan>),
    All,
}

impl BuildManager {
    /// [`Builds::ensure`], building again whatever failure is remembered when `retry_failure`,
    /// with its command drawing on `reserve`.
    pub(super) fn ensure_retrying(
        &self,
        tree: &ignite_core::ids::TreeId,
        product: &str,
        packages: &[String],
        who: Option<&ignite_core::traits::BuildFor>,
        tests: Option<&ignite_core::inputs::TestTargets>,
    ) -> BuildResult {
        let result = self.ensure_prepared(tree, product, packages, who, tests);
        self.run_after_compiling(tree, product, &result);
        result
    }

    fn ensure_prepared(
        &self,
        tree: &ignite_core::ids::TreeId,
        product: &str,
        packages: &[String],
        who: Option<&ignite_core::traits::BuildFor>,
        tests: Option<&ignite_core::inputs::TestTargets>,
    ) -> BuildResult {
        // A tree whose lease is copying another tree's build has its target directories replaced.
        self.run_before_compiling(tree, product);
        let path = self.trees.path(tree);
        if let Err(stopped) = path.map_or(Ok(()), |p| crate::trees::wait_until_seeded(&p)) {
            return self.failure(product, &format!("{}{stopped}", super::NOT_STARTED));
        }
        let retry_failure = who.is_some_and(|w| w.retry_failure);
        let reserve = who.and_then(|w| w.reserve);
        let sweep_cores = who.and_then(ignite_core::traits::BuildFor::sweep);
        let plan = match self.plan_tests(tree, product, packages, tests) {
            Ok(plan) => Plan {
                reserve,
                sweep_cores,
                ..plan
            },
            Err(error) => {
                // An operating-system failure says nothing about the change.
                let marker = if matches!(error, ignite_core::traits::Error::Io(_)) {
                    super::NOT_STARTED
                } else {
                    ""
                };
                return self.failure(product, &format!("{marker}cannot build {product}: {error}"));
            }
        };
        if self.covered_by_other_product(&plan) {
            return BuildResult::Current;
        }
        match self.compare_features(&plan) {
            Ok(features)
                if features.differing.is_empty() && (tests.is_none() || features.complete) =>
            {
                // Both a whole build and compatible held package selections can
                // already have compiled all or part of the requested packages.
                if !plan.request.packages.is_empty() {
                    if self.whole_current(tree, product) {
                        return BuildResult::Current;
                    }
                    let covered = self.covered_packages(&plan, packages);
                    if covered.len() == plan.request.packages.len() {
                        return BuildResult::Current;
                    }
                    if !covered.is_empty()
                        && let Some(narrow) = self.narrow_plan(&plan, &covered)
                    {
                        return self.build(&narrow, retry_failure);
                    }
                }
                self.build(&plan, retry_failure)
            }
            // Building the subset would enable other features on shared dependencies than the
            // whole workspace does, so Cargo would rebuild them, and the next whole build would
            // rebuild them back. The whole workspace is built instead: it holds the subset's
            // binaries, built with the workspace's own features.
            Ok(_) => match self.plan(tree, product, &[]) {
                Ok(whole) => self.build(
                    &Plan {
                        reserve,
                        sweep_cores,
                        ..whole
                    },
                    retry_failure,
                ),
                Err(error) => self.failure(product, &format!("cannot build {product}: {error}")),
            },
            Err(failed) => failed,
        }
    }

    /// Whether `plan`'s exact request and input hash are already held in the tree.
    pub(super) fn is_current(&self, plan: &Plan) -> bool {
        lock(&self.state).held.get(&plan.request) == Some(&plan.hash)
    }

    /// Runs the build, or joins or skips it, holding each output directory for one build. A
    /// remembered failure of the same inputs is answered again unless `retry_failure`.
    pub(super) fn build(&self, plan: &Plan, retry_failure: bool) -> BuildResult {
        let _step = crate::steps::during(format!(
            "building {} in {}",
            plan.request.product, plan.request.tree
        ));
        let flight_key = (plan.request.clone(), plan.hash.clone());
        // The owner can finish before a host-build thread has dropped its reservation.
        let activity = crate::steps::current();
        let cancelled = crate::steps::leave::canceller();
        if self.restores_programs(plan) || self.shares_programs(plan, None) {
            return BuildResult::Current;
        }
        let mut state = lock(&self.state);
        let mut waiting: Option<Waiting> = None;
        let mut queued = None;
        // Whether it waited for outputs since it last found them free.
        let mut waited = false;
        // The builds that have succeeded in this tree, and whether another tree has the programs.
        let builds_made = |state: &State| {
            let here = state.succeeded.get(&plan.request.tree).copied();
            (here, state.held_elsewhere(plan))
        };
        let mut looked_at = builds_made(&state);
        loop {
            if let Some(known) = state.known_result(plan, retry_failure) {
                return known;
            }
            if let Some(flight) = state.flights.get(&flight_key).cloned() {
                state.joined += 1;
                flight.add_waiter();
                drop(state);
                drop(waiting.take());
                let blocker = flight.describe(&plan.request);
                let _waiting = waiting_with_progress(
                    &blocker,
                    Some(Arc::clone(&flight.progress)),
                    Some(BuildWait::Shared),
                );
                let result = flight.join(&cancelled);
                state = lock(&self.state);
                state.joined -= 1;
                if flight.ended_unbuilt(result.as_ref()) && !cancelled() {
                    continue;
                }
                drop(state);
                return result.unwrap_or_else(|| self.stopped_waiting(plan, Some(&blocker)));
            }
            let guessing = activity.as_deref().is_some_and(is_prebuild);
            let blocker = state.output_blocker(plan, guessing, retry_failure);
            // The build it waited for may have made this product's binaries too. Asking now saves
            // taking the outputs, which also waits for the commands reading them. It also saves
            // waiting for the build of another product that took the outputs next.
            let made = builds_made(&state);
            if waited && (blocker.is_none() || made != looked_at) && !cancelled() {
                let free = blocker.is_none();
                looked_at = made;
                waited = !free;
                drop(state);
                match self.left_after_wait(plan) {
                    Left::Nothing => return BuildResult::Current,
                    // While another build has the outputs, an edit can still change which
                    // packages are missing.
                    Left::Part(narrow) if free => {
                        // Leave the queue first, so no union takes up the wider selection.
                        drop((queued, waiting));
                        return self.build(&narrow, retry_failure);
                    }
                    Left::Part(_) | Left::All => {}
                }
                state = lock(&self.state);
                continue;
            }
            // Foreground builds still take priority over speculative work.
            if !guessing {
                state.stop_guess(plan, blocker.map(|busy| busy.0));
            }
            if cancelled() {
                let blocker = blocker.map(|((request, _), flight)| flight.describe(request));
                drop(state);
                return self.stopped_waiting(plan, blocker.as_deref());
            }
            let Some(((request, _), flight)) = blocker else {
                break;
            };
            waited = true;
            record_output_wait(&mut waiting, flight, request, &plan.request);
            if queued.is_none() {
                queued = state.pending.queue(plan, retry_failure);
            }
            state.queued += 1;
            // Woken when a build ends, and every `STOP_RECHECK` to check for cancellation.
            state = self
                .ended
                .wait_timeout(state, STOP_RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
            state.queued -= 1;
        }
        drop(queued);
        drop(waiting);
        let owner = activity.as_deref().map(describe_owner);
        let mut flight = Flight::new(plan.product.outputs.clone(), owner, activity.as_ref());
        flight.program = state.pending.program(plan, retry_failure);
        let flight = Arc::new(flight);
        state.flights.insert(flight_key, Arc::clone(&flight));
        state.started += 1;
        drop(state);

        // From here on, another request that joins the build keeps it going without this one.
        let _keeping = crate::steps::leave::keeping(flight.clone());
        let cancelled = crate::steps::leave::canceller();
        // The guard frees the directories and wakes the joiners even if `run` panics.
        let guard = FlightGuard::new(self, plan.request.clone(), plan.hash.clone(), flight);
        self.run_reserved(plan, guard, retry_failure, &cancelled)
    }

    /// What the builds that `plan` waited for have left it to build.
    fn left_after_wait(&self, plan: &Plan) -> Left {
        // The writer we waited for may have published a superset of our programs, or another
        // tree may have built the same ones meanwhile.
        if self.shares_programs(plan, None) || self.covered_by_other_product(plan) {
            return Left::Nothing;
        }
        // An overlapping selection may have built some or all of these packages.
        let covered = self.built_meanwhile(plan);
        if !covered.is_empty() && covered.len() == plan.request.packages.len() {
            return Left::Nothing;
        }
        self.narrow_plan(plan, &covered)
            .map_or(Left::All, |narrow| Left::Part(Box::new(narrow)))
    }

    fn run_reserved(
        &self,
        plan: &Plan,
        guard: FlightGuard<'_>,
        retry_failure: bool,
        cancelled: &dyn Fn() -> bool,
    ) -> BuildResult {
        let mut prepared = None;
        let writer = self
            .prepare_writer(plan, &guard, &mut prepared, cancelled)
            .and_then(|held| match programs::before_build(plan) {
                Ok(()) => Ok(held),
                Err(error) => Err(self.failure(
                    &plan.request.product,
                    &format!("{}{error}", super::NOT_STARTED),
                )),
            });
        let mut writer = match writer {
            Ok(writer) => writer,
            Err(result) => {
                if plan.measurement.is_some() {
                    guard.finish_measurement(&result, None);
                } else {
                    guard.finish(&result, false);
                }
                return result;
            }
        };
        if plan.measurement.is_some() {
            // Do not retry a failed counter as a damaged output or publish any
            // part of this experiment as an ordinary pass.
            let result = if cancelled() {
                self.stopped_waiting(plan, None)
            } else {
                match self.run_once(plan, guard.progress(), None) {
                    Ok((run, file)) => self.measurement_outcome(&plan.request.product, run, &file),
                    Err(error) => error,
                }
            };
            guard.finish_measurement(&result, writer);
            return result;
        }
        let group = RefCell::new(self.collect_pending(plan, retry_failure));
        let late = guard.flight.program.is_some().then_some(Late {
            group: &group,
            retry: retry_failure,
        });
        let mut package_build = None;
        let (result, remember) = if cancelled() {
            (self.stopped_waiting(plan, None), false)
        } else {
            let key = (plan.request.clone(), plan.hash.clone());
            self.measuring(&key, || {
                let needs_slot = prepared.is_some();
                let run = |plan: &Plan| {
                    // The members of a combined build would start their own if this one stood
                    // aside.
                    let alone = group.borrow().is_none();
                    if needs_slot && prepared.is_none() {
                        return (
                            self.failure(
                                &plan.request.product,
                                &format!("{}the repair lost its build slot", super::NOT_STARTED),
                            ),
                            false,
                        );
                    }
                    // Observe the actual package selection, including a combined build and
                    // any separate retry after it fails, while we own the output directories.
                    let programs = self.test_programs(plan);
                    if alone
                        && !programs.is_empty()
                        && plan.product.programs.is_empty()
                        && crate::steps::class() == Some(super::Class::Land)
                    {
                        guard.flight.test_programs.get_or_init(|| {
                            programs.iter().map(programs::TestProgram::key).collect()
                        });
                    }
                    let outcome = self.run(
                        plan,
                        &guard,
                        &mut prepared,
                        &mut writer,
                        alone,
                        late.as_ref().filter(|_| alone),
                        cancelled,
                    );
                    let built = matches!(outcome.0, BuildResult::Built { .. });
                    self.publish_test_programs(programs, built);
                    if built {
                        package_build = self.package_build(plan);
                    }
                    outcome
                };
                super::pending::run_group(plan, &group, run, cancelled)
            })
        };
        let group = group.into_inner();
        if matches!(result, BuildResult::Built { .. }) {
            if let Some(group) = &group {
                group.publish_programs(self);
            }
            let programs = &plan.product.programs;
            self.copy_built_programs(&plan.path, &plan.request, &plan.hash, programs);
        }
        // Publish what the tree holds before releasing its lock, so cleanup cannot
        // erase the outputs and then have this build record them as current.
        guard.finish_group(&result, remember, group, package_build, writer);
        result
    }
}

pub(super) fn record_output_wait(
    waiting: &mut Option<Waiting>,
    flight: &Flight,
    held: &Request,
    requested: &Request,
) {
    let reason = format!(
        "{} to finish before building {}",
        flight.describe(held),
        requested.product
    );
    let cause = if flight.guess.is_some() {
        BuildWait::PrebuildOutputs
    } else {
        BuildWait::Outputs
    };
    if let Some(waiting) = waiting {
        waiting.update(&reason, Some(&flight.progress), Some(cause));
    } else {
        *waiting = Some(waiting_with_progress(
            &reason,
            Some(Arc::clone(&flight.progress)),
            Some(cause),
        ));
    }
}

pub(crate) fn outputs_overlap(a: &str, b: &str) -> bool {
    // The checkout volume can be case-insensitive. Treat unusual paths
    // conservatively when their relationship cannot be established lexically.
    let a = a.replace('\\', "/").to_ascii_lowercase();
    let b = b.replace('\\', "/").to_ascii_lowercase();
    let (a, b) = (Path::new(&a), Path::new(&b));
    let relative = |path: &Path| {
        !path.as_os_str().is_empty()
            && path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
    };
    !relative(a) || !relative(b) || a.starts_with(b) || b.starts_with(a)
}

fn describe_owner(activity: &Activity) -> String {
    let mut owner = match activity.kind() {
        Kind::Verb(verb) => format!("ignite {verb}"),
        Kind::Loop(name) => name.clone(),
    };
    if let Some(handle) = activity.handle() {
        use std::fmt::Write as _;
        let _ = write!(owner, " {handle}");
    }
    owner
}
