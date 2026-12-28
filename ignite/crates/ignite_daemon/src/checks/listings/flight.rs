//! One enumeration for the equivalent listings asked for at once.
//!
//! A kept listing serves a later tree, but it is kept only once the listing ends. Landing trees
//! that asked for the same family and inputs while neither had ended each ran the `list`
//! command, and each waited out a listing of minutes. The first such caller now lists, and the
//! others wait and take what it made, or its failure.
//!
//! Only a `jsonl` listing is shared: a `nextest` listing needs the builds of its own tree, and a
//! machine-relative one its own calibration.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ignite_core::ids::TreeId;
use ignite_core::protocol::hub::RunStage;

use super::super::time_lines::Stopwatch;
use super::{
    Adapter, CheckRun, Checks, Class, Family, InputHash, Kept, ListError, Listed, Listing,
    ListingKey, OpenTree, Origin, RunOptions, inputs, selected,
};
use crate::server::Context;

/// How often a waiting caller checks whether its work was stopped or its time is over.
const RECHECK: Duration = Duration::from_millis(250);

/// What makes two requests equivalent. A caller does not wait on a lower class's listing, which
/// may be a long time getting cores.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Request {
    listing: ListingKey,
    class: Class,
    stage: RunStage,
}

/// What a listing came to, for the callers that waited for it.
#[derive(Clone)]
enum Outcome {
    Listed {
        partial: bool,
        checks: Vec<Arc<Listed>>,
        /// Where the listing is kept, and the hash of its sources. Each waiting caller compares
        /// the sources with its own tree's, as for any kept listing.
        key: ListingKey,
        sources: InputHash,
    },
    /// The `list` command failed; holds its last output, and whether it failed the same way
    /// twice.
    Failed(PathBuf, bool),
    /// Nothing that holds for another caller, which lists for itself.
    Alone,
}

struct Flight {
    /// The tree being listed. A caller in the same tree does not wait: the listing may itself
    /// be waiting for that caller's builds (see `builds_first`).
    tree: TreeId,
    outcome: Mutex<Option<Outcome>>,
    ended: Condvar,
}

/// The listings underway in this process.
#[derive(Default)]
pub(in crate::checks) struct Flights {
    underway: Mutex<HashMap<Request, Arc<Flight>>>,
    #[cfg(test)]
    pub(in crate::checks) waiting: std::sync::atomic::AtomicUsize,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The caller that lists. Dropping it lets the waiting callers go, so a panic cannot hold them.
struct Leader<'a> {
    flights: &'a Flights,
    request: Request,
    flight: Arc<Flight>,
}

impl Leader<'_> {
    /// Lets no further caller join, and says whether any has: what a listing came to costs
    /// another reading of the tree, which no one should pay for nobody.
    fn close(&self) -> bool {
        self.leave();
        // Each waiting caller holds the flight too.
        Arc::strong_count(&self.flight) > 1
    }

    fn leave(&self) {
        let mut underway = lock(&self.flights.underway);
        // A later flight may hold the request by now.
        if underway
            .get(&self.request)
            .is_some_and(|flight| Arc::ptr_eq(flight, &self.flight))
        {
            underway.remove(&self.request);
        }
    }

    fn end(self, outcome: Outcome) {
        *lock(&self.flight.outcome) = Some(outcome);
    }
}

impl Drop for Leader<'_> {
    fn drop(&mut self) {
        self.leave();
        lock(&self.flight.outcome).get_or_insert(Outcome::Alone);
        self.flight.ended.notify_all();
    }
}

enum Turn<'a> {
    Lead(Leader<'a>),
    Follow(Arc<Flight>),
    Alone,
}

impl Flights {
    fn join(&self, request: Request, tree: &TreeId) -> Turn<'_> {
        let mut underway = lock(&self.underway);
        if let Some(flight) = underway.get(&request) {
            return if flight.tree == *tree {
                Turn::Alone
            } else {
                Turn::Follow(Arc::clone(flight))
            };
        }
        let flight = Arc::new(Flight {
            tree: tree.clone(),
            outcome: Mutex::new(None),
            ended: Condvar::new(),
        });
        underway.insert(request.clone(), Arc::clone(&flight));
        Turn::Lead(Leader {
            flights: self,
            request,
            flight,
        })
    }

    /// The outcome of `flight`, or `None` once `over` says to stop waiting.
    fn wait(flight: &Flight, over: impl Fn() -> bool) -> Option<Outcome> {
        let mut outcome = lock(&flight.outcome);
        loop {
            if let Some(outcome) = outcome.as_ref() {
                return Some(outcome.clone());
            }
            if over() {
                return None;
            }
            outcome = flight
                .ended
                .wait_timeout(outcome, RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

impl Checks {
    /// [`Checks::list_alone`], sharing one enumeration among the equivalent requests of other
    /// trees that arrive while it runs.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::checks) fn list(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        options: &RunOptions,
        run: &mut CheckRun,
        key: Option<ListingKey>,
        kept: Option<(ListingKey, Arc<Kept>)>,
        scope: Option<&[String]>,
    ) -> std::result::Result<Listing, ListError> {
        let shared = family.adapter == Adapter::Jsonl && !family.machine_relative && kept.is_none();
        let request = shared
            .then(|| {
                let selection = selected::Selection::new(family, scope, key.as_ref());
                let listing = selection.map(|s| s.key).or_else(|| key.clone())?;
                // A listing that must not be kept holds for its own caller only.
                (!lock(&self.not_kept).contains(&listing)).then_some(Request {
                    listing,
                    class: options.class,
                    stage: tree.signals.stage(),
                })
            })
            .flatten();
        let turn = request.map_or(Turn::Alone, |r| self.listing_flights.join(r, &tree.id));
        let leader = match turn {
            Turn::Lead(leader) => Some(leader),
            Turn::Alone => None,
            Turn::Follow(flight) => {
                let waiting = Stopwatch::start(ctx);
                let stop = || crate::steps::stop_requested() || tree.listing_expired(ctx);
                let outcome = {
                    let _step = crate::steps::during(format!(
                        "waiting for another tree's listing of {name}"
                    ));
                    #[cfg(test)]
                    self.listing_flights
                        .waiting
                        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Flights::wait(&flight, stop)
                };
                run.slow(
                    ctx,
                    format!("waiting for another tree's listing of {name}"),
                    waiting,
                );
                if tree.listing_expired(ctx) {
                    return Err(ListError::Deadline);
                }
                match outcome {
                    Some(Outcome::Listed {
                        partial,
                        checks,
                        key,
                        sources,
                    }) => {
                        run.listings_kept += 1;
                        if !partial {
                            self.note_listed(name, &checks);
                        }
                        return Ok(Listing {
                            partial,
                            checks,
                            origin: Origin::Kept { key, sources },
                            reads: None,
                        });
                    }
                    Some(Outcome::Failed(output, repeated)) => {
                        if repeated {
                            run.repeated_listings.insert(name.to_owned());
                        }
                        return Err(ListError::Output(output));
                    }
                    Some(Outcome::Alone) | None => None,
                }
            }
        };
        let listed = self.list_alone(ctx, tree, name, family, options, run, key, kept, scope);
        if let Some(leader) = leader
            && leader.close()
        {
            let repeated = run.repeated_listings.contains(name);
            // A stopped or expired caller's failure says nothing about another's.
            let cut_short = crate::steps::stop_requested() || tree.listing_expired(ctx);
            leader.end(match &listed {
                Ok(listing) => Self::shareable(ctx, tree, family, listing),
                Err(ListError::Output(output)) if !cut_short => {
                    Outcome::Failed(output.clone(), repeated)
                }
                Err(_) => Outcome::Alone,
            });
        }
        listed
    }

    /// `listing` as other callers may use it: one that will be kept, with its sources' hash.
    fn shareable(ctx: &Context, tree: &OpenTree, family: &Family, listing: &Listing) -> Outcome {
        let (key, sources) = match &listing.origin {
            Origin::Kept { key, sources } => (key.clone(), sources.clone()),
            Origin::Made { key: Some(key) } => {
                let paths =
                    Self::listed_source_paths(ctx, tree, &tree.graph, family, &listing.checks);
                let Ok(ids) = inputs::object_ids(ctx.git.as_ref(), &tree.path, &paths) else {
                    return Outcome::Alone;
                };
                (key.clone(), Self::sources_hash(&ids))
            }
            Origin::Made { key: None } | Origin::Scoped => return Outcome::Alone,
        };
        Outcome::Listed {
            partial: listing.partial,
            checks: listing.checks.clone(),
            key,
            sources,
        }
    }
}
