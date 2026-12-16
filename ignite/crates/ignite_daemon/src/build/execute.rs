//! Join a running build or reserve its outputs before asking for space and running it.

use std::path::{Component, Path};
use std::sync::{Arc, PoisonError};

use ignite_core::traits::BuildResult;

use super::flight::{FlightGuard, STOP_RECHECK, is_prebuild};
use super::{BuildManager, Flight, Plan, Request, Usage, lock};
use crate::steps::waited::{BuildWait, waiting_with_progress};
use crate::steps::{Activity, Kind, Waiting};

impl BuildManager {
    /// [`Builds::ensure`], building again whatever failure is remembered when `retry_failure`,
    /// with its command drawing on `reserve`.
    pub(super) fn ensure_retrying(
        &self,
        tree: &ignite_core::ids::TreeId,
        product: &str,
        packages: &[String],
        retry_failure: bool,
        reserve: Option<ignite_core::traits::Reserve>,
        scheduled_reserve: bool,
    ) -> BuildResult {
        // A tree whose lease is copying another tree's build has its target directories replaced.
        self.run_before_compiling(tree, product);
        let path = self.trees.path(tree);
        if let Err(stopped) = path.map_or(Ok(()), |p| crate::trees::wait_until_seeded(&p)) {
            return self.failure(product, &stopped);
        }
        let plan = match self.plan(tree, product, packages) {
            Ok(plan) => Plan {
                reserve,
                scheduled_reserve,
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
        match self.differing_features(&plan) {
            Ok(differing) if differing.is_empty() => {
                // A test listing can build several packages before the run asks for just one.
                // Reuse its binaries when the larger build is still current.
                if !plan.request.packages.is_empty()
                    && (self.is_current(&plan)
                        || self
                            .plan(tree, product, &[])
                            .is_ok_and(|whole| self.is_current(&whole))
                        || self.current_test_superset(&plan))
                {
                    return BuildResult::Current;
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
                        scheduled_reserve,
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

    /// Whether a larger set of Cargo test binaries already holds the requested binaries.
    /// Both builds must match the workspace's features so nextest can select either set
    /// without recompiling shared dependencies.
    pub(super) fn current_test_superset(&self, plan: &Plan) -> bool {
        let [cargo, subcommand, ..] = plan.args.as_slice() else {
            return false;
        };
        if cargo != "cargo"
            || !matches!(subcommand.as_str(), "test" | "nextest")
            || !plan.args.iter().any(|arg| arg == "--no-run")
            || plan.request.packages.is_empty()
        {
            return false;
        }
        let request = &plan.request;
        let supersets: Vec<_> = lock(&self.state)
            .held
            .keys()
            .filter(|held| {
                held.tree == request.tree
                    && held.product == request.product
                    && held.packages.len() > request.packages.len()
                    && request
                        .packages
                        .iter()
                        .all(|p| held.packages.binary_search(p).is_ok())
            })
            .map(|held| held.packages.clone())
            .collect();
        supersets.iter().any(|packages| {
            self.plan(&request.tree, &request.product, packages)
                .is_ok_and(|larger| {
                    larger.request.packages == *packages
                        && super::pending::compatible(plan, &larger)
                        && self.is_current(&larger)
                        && self
                            .differing_features(&larger)
                            .is_ok_and(|diff| diff.is_empty())
                })
        })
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
        let cancelled = || {
            activity
                .as_ref()
                .is_some_and(|activity| activity.cancelled())
        };
        let compiled = self.tree_control.get().is_some() && self.tracks_compiled_outputs(plan);
        let mut state = lock(&self.state);
        let mut waiting: Option<Waiting> = None;
        let mut queued = None;
        loop {
            if state.held.get(&plan.request) == Some(&plan.hash) {
                return BuildResult::Current;
            }
            if let Some((hash, output)) = state.failed.get(&plan.request)
                && *hash == plan.hash
                && !retry_failure
            {
                // Nothing ran for this request, so it reports no usage.
                return BuildResult::Failed {
                    output: output.clone(),
                    usage: Usage::default(),
                };
            }
            if let Some(flight) = state.flights.get(&flight_key).cloned() {
                state.joined += 1;
                drop(state);
                drop(waiting.take());
                let blocker = flight.describe(&plan.request);
                let _waiting = waiting_with_progress(
                    &blocker,
                    Some(Arc::clone(&flight.progress)),
                    Some(BuildWait::Shared),
                );
                let result = flight.wait(&cancelled);
                lock(&self.state).joined -= 1;
                return result.unwrap_or_else(|| self.stopped_waiting(plan, Some(&blocker)));
            }
            // The tree command lock protects cleanup across all products. Build flights
            // only exclude other writers of the same directories, including nested outputs.
            let in_tree = || {
                state
                    .flights
                    .iter()
                    .filter(|((request, _), _)| request.tree == plan.request.tree)
            };
            let blocker = in_tree().find(|(_, flight)| {
                plan.product
                    .outputs
                    .iter()
                    .any(|dir| flight.outputs.iter().any(|held| outputs_overlap(held, dir)))
            });
            // Foreground builds still take priority over speculative work.
            if activity.as_deref().is_none_or(|own| !is_prebuild(own))
                && let Some(((held, _), flight)) = in_tree().find(|entry| {
                    entry.1.guess.is_some()
                        && (compiled || blocker.is_some_and(|busy| busy.0 == entry.0))
                })
            {
                flight.stop_guess(held, &plan.request);
            }
            if cancelled() {
                let blocker = blocker.map(|((request, _), flight)| flight.describe(request));
                drop(state);
                return self.stopped_waiting(plan, blocker.as_deref());
            }
            let Some(((request, _), flight)) = blocker else {
                break;
            };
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
        let flight = Arc::new(Flight::new(
            plan.product.outputs.clone(),
            owner,
            activity.as_ref(),
        ));
        state.flights.insert(flight_key, Arc::clone(&flight));
        state.started += 1;
        drop(state);

        // The guard frees the directories and wakes the joiners even if `run` panics.
        let guard = FlightGuard::new(self, plan.request.clone(), plan.hash.clone(), flight);
        self.run_reserved(plan, guard, retry_failure, &cancelled)
    }

    fn run_reserved(
        &self,
        plan: &Plan,
        guard: FlightGuard<'_>,
        retry_failure: bool,
        cancelled: &dyn Fn() -> bool,
    ) -> BuildResult {
        let mut prepared = match self.prepare_space(plan, &guard, cancelled) {
            Ok(prepared) => prepared,
            Err(result) => {
                if plan.measurement.is_some() {
                    guard.finish_measurement(&result);
                } else {
                    guard.finish(&result, false);
                }
                return result;
            }
        };
        let _writer = match self.writer(plan, cancelled) {
            Ok(writer) => writer,
            Err(error) => {
                let result = self.failure(
                    &plan.request.product,
                    &format!("{}{error}", super::NOT_STARTED),
                );
                if plan.measurement.is_some() {
                    guard.finish_measurement(&result);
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
                match self.run_once(plan, guard.progress()) {
                    Ok((run, file)) => self.measurement_outcome(&plan.request.product, run, &file),
                    Err(error) => error,
                }
            };
            guard.finish_measurement(&result);
            return result;
        }
        let mut group = self.collect_pending(plan, retry_failure);
        let (result, remember) = if cancelled() {
            (self.stopped_waiting(plan, None), false)
        } else {
            let key = (plan.request.clone(), plan.hash.clone());
            self.measuring(&key, || {
                let needs_slot = prepared.is_some();
                let run = |plan: &Plan| {
                    if needs_slot && prepared.is_none() {
                        return (
                            self.failure(&plan.request.product, "the repair lost its build slot"),
                            false,
                        );
                    }
                    self.run(plan, &guard, &mut prepared, cancelled)
                };
                super::pending::run_group(plan, group.as_mut(), run, cancelled)
            })
        };
        // Publish what the tree holds before releasing its lock, so cleanup cannot
        // erase the outputs and then have this build record them as current.
        guard.finish_group(&result, remember, group);
        result
    }
}

fn record_output_wait(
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

fn outputs_overlap(a: &str, b: &str) -> bool {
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
