//! Listing and keying the checks of a set of families, and running the prepared checks, for
//! every verb and for the landing gate, which stops at the first fault it knows of (see
//! "Landing" in `docs/ignite.md`). Each family is listed, and run, on a thread of its own
//! ([`on_threads`]); the landing gate lists in two rounds, so a fault found without building
//! anything stops it before the families that need a product are listed.

mod probe;
pub(super) mod retirement;
mod stage;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::panic::resume_unwind;
use std::sync::Arc;
use std::thread;

use ignite_core::ids::{CheckName, InputHash};
use ignite_core::manifest::Family;
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::{CachedResult, ListingKey};

use super::listings::{Kept, Listing, Origin};
use super::package_listings::Reuse;
use super::time_lines::Stopwatch;

/// The landing gate's test for a family it leaves unlisted, given its name and declaration.
pub(crate) type Cold<'a> = &'a (dyn Fn(&str, &Family) -> bool + Sync);

/// How the landing gate lists: `cold` says which families it leaves unlisted before listing,
/// and `defer` moves to `run.cold_families` each family whose listing failed only because the
/// gate would not build a product for it, so that refusal is not read as a fault.
pub(crate) struct Gating<'a> {
    pub(crate) cold: Cold<'a>,
    pub(crate) defer: &'a dyn Fn(&mut CheckRun),
}
use super::{
    BeforeFamily, CheckRun, Checks, Keyed, ListError, ListingBuildFailure, OpenTree, Prepared,
    RunOptions,
};
use crate::server::Context;

impl Checks {
    /// Registers a step run before executing uncached checks of a family in a tree.
    pub fn before_family(&self, step: BeforeFamily) {
        let _ = self.before_family.set(step);
    }

    pub(super) fn run_before_family(
        &self,
        tree: &ignite_core::ids::TreeId,
        family: &str,
    ) -> std::io::Result<Option<std::fs::File>> {
        self.before_family
            .get()
            .map_or(Ok(None), |step| step(tree, family))
    }
}

impl Checks {
    /// Lists and keys the checks of each family named that this machine runs. A family whose
    /// listing fails is recorded in `run` as incomplete; a check whose inputs cannot be
    /// resolved is kept in `broken`.
    pub(crate) fn prepare(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[&str],
        options: &RunOptions,
        run: &mut CheckRun,
    ) -> Vec<Prepared> {
        self.prepare_scoped(ctx, tree, families, &BTreeMap::new(), options, run)
    }

    /// [`Checks::prepare`], with package or group selectors from `ignite test <names>`.
    pub(crate) fn prepare_scoped(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[&str],
        scopes: &BTreeMap<String, Vec<String>>,
        options: &RunOptions,
        run: &mut CheckRun,
    ) -> Vec<Prepared> {
        let among: Vec<(&str, &Family)> = self
            .families()
            .filter(|(n, _)| families.contains(n))
            .collect();
        self.prepare_families(ctx, tree, &among, options, run, None, scopes, None)
    }

    /// [`Checks::prepare`] for exactly the families given, whether or not this machine runs
    /// them, which tip verification needs to know the checks other machines run.
    pub(crate) fn prepare_among(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        options: &RunOptions,
        run: &mut CheckRun,
    ) -> Vec<Prepared> {
        self.prepare_families(ctx, tree, among, options, run, None, &BTreeMap::new(), None)
    }

    /// [`Checks::prepare_among`] for the landing gate, which stops at the first fault it knows
    /// of: a check whose manifest entry is invalid, a listing that failed, or a build that
    /// failed. The families that can be listed without building anything (a kept listing, or a
    /// `list` that needs no product) are listed first, while the products the others need build,
    /// so such a fault refuses the landing before any other family is listed or any check runs.
    /// The families not listed are named in `run.unlisted`.
    ///
    /// A family whose listing would need a build, and whose newest listing shows every check
    /// already passed at the tree's inputs, is answered from that listing without building or
    /// listing (see `prepare/probe.rs`).
    ///
    /// A family for which `cold` holds (its listing needs a product the tree has never built)
    /// and of which no listing is kept is not listed, and is named in `run.cold_families`.
    /// `scopes` names the groups to list some families for.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare_gate(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        options: &RunOptions,
        run: &mut CheckRun,
        cold: Cold<'_>,
        scopes: &BTreeMap<String, Vec<String>>,
    ) -> Vec<Prepared> {
        self.prepare_families(
            ctx,
            tree,
            among,
            options,
            run,
            Some(&Gating {
                cold,
                defer: &|_| {},
            }),
            scopes,
            None,
        )
    }

    /// `gate` is the landing gate's test for a family it leaves unlisted; `None` for every
    /// other caller, which lists every family and does not stop at the first fault. `scopes`
    /// names the packages or groups to list some families for.
    ///
    /// Outside the landing gate each family is listed on a thread of its own, so a family whose
    /// `list` needs no product, or a product already current, is listed while another family's
    /// product builds, and the products of different families build at once where the
    /// scheduler grants the cores. What the threads find is added to `run` in the families'
    /// order, as if they had been listed one after another.
    ///
    /// The landing gate lists in two rounds, because it stops at the first fault. First it
    /// lists the families that build nothing to be listed, each on a thread of its own, while
    /// every product the other families need to be listed builds. When that round finds no
    /// fault, it lists the other families at once, whose products are by then current. A
    /// fault in the first round leaves the other families unlisted, but the gate still waits
    /// for the builds already started; their products are current for the next attempt.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(super) fn prepare_families(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        options: &RunOptions,
        run: &mut CheckRun,
        gate: Option<&Gating<'_>>,
        scopes: &BTreeMap<String, Vec<String>>,
        only: Option<&HashSet<CheckName>>,
    ) -> Vec<Prepared> {
        let defer = gate.map(|gate| gate.defer);
        // Every family's listing hash from one reading of the tree, and one request for every
        // kept listing, so a hub that cannot be reached costs its timeout once, not once per
        // family.
        let hashing = Stopwatch::start(ctx);
        let names = self.listing_names(ctx, tree, among, options);
        let among: &[(&str, &Family)] = &among
            .iter()
            .map(|&(name, family)| (name, names.get(name).unwrap_or(family)))
            .collect::<Vec<_>>();
        let mut hashes = self.listing_hashes(ctx, tree, among);
        tree.gate_paths.key(&mut hashes);
        run.slow(ctx, "hashing the families' inputs", hashing);
        let reading = Stopwatch::start(ctx);
        // A published measurement listing can tell other verifiers what this OS must pass.
        // A runner must list locally to observe its own current calibration, unless tip
        // verification already listed the family here at this commit (see `own_measured`).
        let mut reusable = hashes.clone();
        let mut measured = HashMap::new();
        for &(name, family) in among {
            if family.machine_relative
                && let Some(hash) = reusable.remove(name)
                && options.class == Class::Tip
                && let Some(own) = self.own_measured(name, &hash)
            {
                measured.insert(name.to_owned(), own);
            }
        }
        let mut kept = self.kept_for(reusable);
        kept.extend(measured);
        self.kept_narrowed(tree, among, &hashes, scopes, options, &mut kept);
        run.slow(ctx, "reading kept listings", reading);
        // A `nextest` family that misses its kept listing may reuse its newest listing for the
        // packages whose test names cannot have changed (see `package_listings`).
        let reusing = Stopwatch::start(ctx);
        let missed: Vec<_> = among
            .iter()
            .copied()
            .filter(|(name, _)| !kept.contains_key(*name))
            .filter(|(name, _)| {
                matches!(options.verb.as_str(), "test" | "replay") || !scopes.contains_key(*name)
            })
            .collect();
        let mut reuse: BTreeMap<String, Reuse> = on_threads(missed, |(name, family), _| {
            let reuse = self.reuse(ctx, tree, name, family)?;
            Some((name.to_owned(), reuse.within(scopes.get(name))))
        })
        .into_iter()
        .filter_map(|(found, _)| found)
        .collect();
        run.slow(ctx, "comparing newest listings by package", reusing);
        let mut among = among.to_vec();
        // The landing gate, `ignite test` (`only`), and tip/train rounds can answer a family
        // from its newest listing without building its listing products when its listing inputs
        // did not change and every required check already has a passing cached verdict.
        let answering = Stopwatch::start(ctx);
        let answered = if gate.is_some() || only.is_some() || options.class == Class::Tip {
            self.answer_by_newest_listings(
                ctx,
                tree,
                &mut among,
                &hashes,
                options,
                run,
                only,
                |name| {
                    kept.contains_key(name)
                        || reuse.contains_key(name)
                        || options.class == Class::Tip && tree.gate_paths.get(name).is_some()
                        || only.is_none() && scopes.contains_key(name)
                },
            )
        } else {
            Vec::new()
        };
        run.slow(ctx, "taking checks from newest listings", answering);
        if let Some(gate) = gate {
            among.retain(|&(name, family)| {
                let whole = matches!(reuse.get(name), Some(Reuse::Whole(_)));
                let unlisted = !kept.contains_key(name) && !whole && (gate.cold)(name, family);
                if unlisted {
                    run.cold_families.push(name.to_owned());
                }
                !unlisted
            });
        }
        // Neither a gate nor names: the caller needs the whole inventory, such as a landing that
        // confirms which checks were deleted.
        let whole = gate.is_none() && only.is_none();
        Self::leave_whole_lists(
            tree,
            &mut among,
            scopes,
            run,
            |name| kept.contains_key(name) || reuse.contains_key(name),
            |name, family| {
                self.cannot_list_whole(ctx, name, family)
                    || !whole && self.leaves_whole(ctx, name, family, options)
            },
        );
        let work: Vec<FamilyWork> = among
            .iter()
            .map(|&(name, family)| FamilyWork {
                name,
                family,
                key: hashes.get(name).map(|hash| ListingKey {
                    family: name.to_owned(),
                    hash: hash.clone(),
                }),
                kept: kept.remove(name),
                scope: scopes.get(name).cloned(),
                reuse: reuse.remove(name),
            })
            .collect();
        let _programs = self.stage_listing_programs(ctx, tree, &work, options);
        let Some(defer) = defer else {
            let mut prepared = answered;
            prepared.extend(self.prepare_at_once(ctx, tree, work, options, run, only));
            if options.class == Class::Tip {
                self.share_platform_listings(
                    &prepared,
                    ctx.config.effective_candidate().is_some(),
                    &hashes,
                );
            }
            return prepared;
        };
        // The families that build nothing to be listed are listed first, at once, while the
        // products the others need to be listed build.
        let (free, building): (Vec<FamilyWork>, Vec<FamilyWork>) =
            work.into_iter().partition(|w| {
                let needs = w.family.list_needs.as_ref().unwrap_or(&w.family.needs);
                w.kept.is_some() || needs.is_empty() || matches!(w.reuse, Some(Reuse::Whole(_)))
            });
        let mut products: Vec<(String, String)> = Vec::new();
        // A family listed for its changed packages alone builds only theirs when it is listed,
        // so its whole product is not built here.
        for w in building
            .iter()
            .filter(|w| w.reuse.is_none() && w.scope.is_none())
        {
            for product in w.family.list_needs.as_ref().unwrap_or(&w.family.needs) {
                if !products.iter().any(|(p, _)| p == product) {
                    // One command buys the shared product. Charge its first requester.
                    products.push((product.clone(), w.name.to_owned()));
                }
            }
        }
        let mut prepared = answered;
        prepared.extend(self.list_while_building(ctx, tree, free, &products, options, run));
        // A product the gate would not build is no fault: the families that need it to be
        // listed meet the same refusal below, and are left to tip verification.
        defer(run);
        if known_fault(&prepared, run) {
            run.unlisted
                .extend(building.iter().map(|w| w.name.to_owned()));
            return prepared;
        }
        prepared.extend(self.prepare_at_once(ctx, tree, building, options, run, only));
        defer(run);
        prepared
    }

    /// Prepares each family of `work` on a thread of its own, and adds what each found to
    /// `run` in order.
    fn prepare_at_once(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        work: Vec<FamilyWork>,
        options: &RunOptions,
        run: &mut CheckRun,
        only: Option<&HashSet<CheckName>>,
    ) -> Vec<Prepared> {
        if tree.listing_expired(ctx) {
            return Vec::new();
        }
        let _pending = self.stage_listing_builds(ctx, tree, &work, options);
        let found = on_threads(work, |one, own| {
            if tree.listing_expired(ctx) {
                return None;
            }
            self.prepare_family(ctx, tree, one, options, own, only)
        });
        let mut prepared = Vec::new();
        for (one, own) in found {
            run.absorb(own);
            prepared.extend(one);
        }
        prepared
    }

    /// Prepares each family of `free` on a thread of its own while each of `products` builds
    /// on another, and adds what each found to `run`: the families' findings in order, then
    /// the builds'. On 2026-11-19 `ignite check` of a one-card comment change listed 26
    /// families one after another and built the two products it needed only when the
    /// listing reached the families that needed them, so 137 s went to listing.
    fn list_while_building(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        free: Vec<FamilyWork>,
        products: &[(String, String)],
        options: &RunOptions,
        run: &mut CheckRun,
    ) -> Vec<Prepared> {
        let jobs = products
            .iter()
            .map(Job::Build)
            .chain(free.into_iter().map(|w| Job::List(Box::new(w))))
            .collect();
        let found = on_threads(jobs, |job, own| match job {
            Job::Build((product, family)) => {
                let _listing = crate::steps::listing_family(family);
                let who = super::execute::build_for(options, Some(family));
                // A failure is recorded in `own`, which the gate reads as a fault.
                let _ =
                    self.build_products(ctx, tree, std::slice::from_ref(product), &[], &who, own);
                None
            }
            Job::List(one) => self.prepare_family(ctx, tree, *one, options, own, None),
        });
        let (built, listed): (Vec<_>, Vec<_>) = found
            .into_iter()
            .enumerate()
            .partition(|(i, _)| *i < products.len());
        let mut prepared = Vec::new();
        for (_, (one, own)) in listed.into_iter().chain(built) {
            run.absorb(own);
            prepared.extend(one);
        }
        prepared
    }

    /// Idle discovery can skip a commit it already measured. The scheduled
    /// run still needs the adapter's verdict for that commit on this machine.
    fn commit_listing(&self, ctx: &Context, tree: &OpenTree, name: &str) -> Option<Listing> {
        let head = self.trees.head(&tree.path).ok()?;
        Some(Listing {
            partial: false,
            checks: vec![Arc::new(super::Listed {
                check: CheckName::new(format!("{name}:{head}")).ok()?,
                digest: Some(format!("{}:{head}", ctx.machine)),
                candidate_required: false,
                rule_sample: false,
                location: None,
                inputs: Arc::default(),
                package: None,
                target: None,
                refused: None,
            })],
            origin: Origin::Made { key: None },
            reads: None,
        })
    }

    /// Lists one family, or takes its kept listing, and keys its checks. `None` when it has
    /// no listing, after recording why in `run`.
    fn prepare_family(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        work: FamilyWork,
        options: &RunOptions,
        run: &mut CheckRun,
        only: Option<&HashSet<CheckName>>,
    ) -> Option<Prepared> {
        let (name, family, key) = (work.name, work.family, work.key.clone());
        // A train's narrowed listing must still name its witnesses when it is made again.
        let narrowed = tree.gate_paths.groups().contains_key(name);
        let scope = work.scope.clone().filter(|_| only.is_some() || narrowed);
        let mut listing = if family.schedule_commit && options.verb == "native" {
            self.commit_listing(ctx, tree, name)?
        } else {
            let listed = self.list_family(ctx, tree, work, options, run);
            Self::listed_or_noted(tree, name, listed, run)?
        };
        let keying = Stopwatch::start(ctx);
        let (mut keyed, mut broken, mut sources) =
            self.key_listing(ctx, tree, (name, family), &listing, only);
        run.slow(ctx, format!("keying {name}"), keying);
        if let Origin::Kept {
            key: old,
            sources: kept,
        } = &listing.origin
            && sources.as_ref() != Some(kept)
        {
            // A different tree may have replaced this listing under the same key.
            self.forget(old);
            self.forget_foreign(name);
            if only.is_none()
                && !listing.partial
                && let Some(current) = sources.as_ref()
                && let Some(prepared) =
                    self.displaced_listing(ctx, tree, family, options, old, current)
            {
                run.authoritative_listings.insert(
                    name.to_owned(),
                    prepared
                        .keyed
                        .iter()
                        .map(|k| k.listed.check.clone())
                        .collect(),
                );
                return Some(prepared);
            }
            let retry = self.relist_work(ctx, tree, name, family, key, scope);
            let listed = self.list_family(ctx, tree, retry, options, run);
            listing = Self::listed_or_noted(tree, name, listed, run)?;
            let keying = Stopwatch::start(ctx);
            (keyed, broken, sources) = self.key_listing(ctx, tree, (name, family), &listing, only);
            run.slow(ctx, format!("keying {name}"), keying);
        }
        if !retirement::allowed(ctx, self, name, &listing, options, run) {
            return None;
        }
        let partial = listing.partial;
        if !partial
            && only.is_none()
            && !matches!(listing.origin, Origin::Scoped)
            && broken.is_empty()
        {
            run.authoritative_listings.insert(
                name.to_owned(),
                listing.checks.iter().map(|c| c.check.clone()).collect(),
            );
        }
        match (&listing.origin, sources) {
            (Origin::Made { key: Some(key) }, Some(sources)) => {
                let keeping = Stopwatch::start(ctx);
                let mut kept = Kept {
                    sources,
                    checks: listing.checks,
                    reads: listing.reads,
                    packages: None,
                    digest_inputs: Self::digest_inputs_hash(ctx, tree, family),
                };
                kept.packages = self.packages_of(ctx, tree, family, &kept);
                if family.machine_relative {
                    self.keep_measured(key, &kept);
                }
                if partial {
                    self.keep_partial(tree, family, options, key.clone(), kept);
                } else {
                    self.keep(key.clone(), kept);
                }
                run.slow(ctx, format!("keeping the listing of {name}"), keeping);
            }
            // A listing that must not be kept still names the family's checks, which is all
            // `ignite test <word>` asks of a family's newest listing.
            (Origin::Made { .. }, sources) if !partial && !listing.checks.is_empty() => {
                let mut kept = Kept {
                    sources: sources.unwrap_or_else(|| Self::sources_hash(&[])),
                    checks: listing.checks,
                    reads: listing.reads,
                    packages: None,
                    digest_inputs: Self::digest_inputs_hash(ctx, tree, family),
                };
                kept.packages = self.packages_of(ctx, tree, family, &kept);
                self.keep_names(name, &kept);
            }
            _ => {}
        }
        Some(Prepared {
            family: name.to_owned(),
            keyed,
            broken,
        })
    }

    /// Lists a family's checks, reusing package listings whose inputs have not changed.
    fn list_family(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        work: FamilyWork,
        options: &RunOptions,
        run: &mut CheckRun,
    ) -> std::result::Result<Listing, ListError> {
        let FamilyWork {
            name,
            family,
            key,
            kept,
            scope,
            reuse,
        } = work;
        match reuse {
            Some(Reuse::Whole(base)) => {
                run.listings_kept += 1;
                self.note_listed(name, &base.checks);
                Ok(Listing {
                    partial: false,
                    checks: base.checks,
                    origin: Origin::Made { key },
                    reads: base.reads,
                })
            }
            Some(Reuse::Partial { base, changed }) => {
                let mut list = |scope| {
                    self.list(
                        ctx,
                        tree,
                        name,
                        family,
                        options,
                        run,
                        key.clone(),
                        None,
                        scope,
                    )
                };
                list(Some(changed.as_slice())).and_then(|fresh| {
                    let merged = Self::merged(base, &changed, fresh, key.clone());
                    if merged.checks.is_empty() {
                        // Confirm that the whole family is empty before refusing it.
                        list(None)
                    } else {
                        Ok(merged)
                    }
                })
            }
            Some(Reuse::Named { base, changed: new }) => {
                self.list_named(ctx, tree, (name, family), options, run, key, (base, new))
            }
            // A gate's scope of packages the filterset leaves out or that have no tests: the
            // listing would compile them and list nothing.
            None if kept.is_none()
                && scope
                    .as_ref()
                    .is_some_and(|s| family.lists_none_of(s, &tree.graph)) =>
            {
                Ok(Listing {
                    partial: false,
                    checks: Vec::new(),
                    origin: Origin::Scoped,
                    reads: None,
                })
            }
            None => self.list_remembering_foreign(
                ctx,
                tree,
                (name, family),
                options,
                run,
                key,
                kept,
                scope.as_deref(),
            ),
        }
    }

    /// Looks up every prepared check in one request, then runs each family's misses, each
    /// family on a thread of its own so that the products they need build at once where the
    /// scheduler grants the cores. What each found is added to `run` in the families' order.
    #[allow(clippy::type_complexity)]
    pub(crate) fn run_prepared(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        prepared: Vec<Prepared>,
        options: &RunOptions,
        run: &mut CheckRun,
    ) {
        self.run_prepared_with_stop(ctx, tree, prepared, options, run, None);
    }

    /// [`Checks::run_prepared`], stopping before new builds or attempts once `stop` is raised.
    pub(crate) fn run_prepared_with_stop(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        prepared: Vec<Prepared>,
        options: &RunOptions,
        run: &mut CheckRun,
        stop: Option<&std::sync::atomic::AtomicBool>,
    ) {
        self.run_prepared_keeping(ctx, tree, prepared, options, run, stop, &|_, _| true);
    }

    /// [`Checks::run_prepared_with_stop`], answering a check from the cache only where `keep`
    /// accepts its cached result. Every other check runs.
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    pub(crate) fn run_prepared_keeping(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        prepared: Vec<Prepared>,
        options: &RunOptions,
        run: &mut CheckRun,
        stop: Option<&std::sync::atomic::AtomicBool>,
        keep: &(dyn Fn(&Keyed, &CachedResult) -> bool + Sync),
    ) {
        let head = options
            .session
            .as_ref()
            .and_then(|_| self.trees.head(&tree.path).ok());
        let looking = Stopwatch::start(ctx);
        let hits = self.lookup_in_tree(ctx, tree, &prepared, options);
        run.slow(ctx, "looking up cached results", looking);
        let mut hits = hits.into_iter();
        let families: Vec<(String, Vec<(Keyed, Option<CachedResult>)>)> = prepared
            .into_iter()
            .map(|family| {
                let items = family.keyed.into_iter().map(|k| {
                    let hit = hits.next().flatten().filter(|hit| keep(&k, hit));
                    (k, hit)
                });
                (family.family, items.collect())
            })
            .collect();
        let hashes: HashMap<CheckName, InputHash> = families
            .iter()
            .flat_map(|(_, items)| items)
            .map(|(keyed, _)| (keyed.listed.check.clone(), keyed.key.hash.clone()))
            .collect();
        let _pending = self.stage_execution_builds(ctx, tree, &families, options);
        let stop = stop.map(|flag| super::execute::Stop::beside(tree, flag));
        let ran = on_threads(families, |(name, items), own| {
            self.execute(ctx, tree, &name, items, options, own, stop);
        });
        for ((), own) in ran {
            // The daemon compares session outcomes to detect shared failures.
            self.cache.note_sightings(
                options.session.as_ref(),
                &options.verb,
                &own,
                &hashes,
                head.as_ref(),
            );
            run.absorb(own);
        }
    }

    /// The package hashes to keep with a listing of `family`: those of a `nextest` family whose
    /// listing names a package for every test, `None` for any other.
    fn packages_of(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        kept: &Kept,
    ) -> Option<BTreeMap<String, InputHash>> {
        let named = kept.checks.iter().all(|c| c.package.is_some());
        (family.adapter == ignite_core::manifest::Adapter::Nextest && named)
            .then(|| self.package_hashes(ctx, tree, family, kept))
            .flatten()
    }

    /// The listing, or `None` after recording in `run` why there is none.
    fn listed_or_noted(
        tree: &OpenTree,
        name: &str,
        listed: std::result::Result<Listing, ListError>,
        run: &mut CheckRun,
    ) -> Option<Listing> {
        match listed {
            Ok(listing) => Some(listing),
            Err(ListError::Deadline) => None,
            Err(ListError::Whole) => {
                run.leave_whole(name);
                None
            }
            // A listing that was ended says nothing about the family.
            Err(ListError::Build(product, _))
                if crate::steps::leave::left()
                    && !run.build_failures.iter().any(|(p, _)| *p == product) =>
            {
                None
            }
            Err(ListError::Output(_)) if crate::steps::leave::left() => None,
            Err(ListError::Build(product, output)) => {
                run.listing_build_failures.push(ListingBuildFailure {
                    family: name.to_owned(),
                    product,
                    output,
                });
                None
            }
            Err(ListError::Output(output)) => {
                super::gate::drain::listing_failed(tree, name, &output);
                run.incomplete_families.push((name.to_owned(), output));
                tree.halt();
                None
            }
        }
    }
}

/// Calls `work` on each item on a thread of its own, each with a fresh [`CheckRun`] to record
/// in, and returns what each call returned with its run, in the items' order. Each thread works
/// for the calling thread's activity, so its builds are charged to the same command and
/// `ignite status` shows what it does. A panic on a thread is raised again here.
pub(super) fn on_threads<I: Send, T: Send>(
    items: Vec<I>,
    work: impl Fn(I, &mut CheckRun) -> T + Sync,
) -> Vec<(T, CheckRun)> {
    let activity = crate::steps::current();
    let leaves = crate::steps::leave::flags();
    let timing = crate::steps::timing::fork(activity.as_ref(), items.len());
    let work = &work;
    thread::scope(|scope| {
        let threads: Vec<_> = items
            .into_iter()
            .map(|item| {
                let activity = activity.clone();
                let (timing, leaves) = (timing.as_ref(), &leaves);
                scope.spawn(move || {
                    let _leaves = crate::steps::leave::enter(leaves);
                    let _entered = activity.as_ref().map(crate::steps::Activity::enter);
                    let _timed = timing.map(crate::steps::timing::Fork::enter);
                    let mut own = CheckRun::default();
                    let found = work(item, &mut own);
                    (found, own)
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().unwrap_or_else(|panic| resume_unwind(panic)))
            .collect()
    })
}

/// One family to prepare: its name and declaration, the key its listing is kept under, the
/// kept listing found for it, if any, and the packages to list it for, if only some.
struct FamilyWork<'a> {
    name: &'a str,
    family: &'a Family,
    key: Option<ListingKey>,
    kept: Option<(ListingKey, Arc<Kept>)>,
    scope: Option<Vec<String>>,
    /// How much of the family's newest listing serves, when it has no kept listing.
    reuse: Option<Reuse>,
}

/// One piece of the landing gate's first round of listing: a product to build, or a family to
/// list that builds nothing to be listed.
enum Job<'a, 'p> {
    Build(&'p (String, String)),
    List(Box<FamilyWork<'a>>),
}

/// Whether listing has already found a fault that refuses a landing: a failed build or
/// listing, or a listed check that cannot be keyed, such as one whose manifest entry is invalid.
fn known_fault(prepared: &[Prepared], run: &CheckRun) -> bool {
    !run.build_failures.is_empty()
        || !run.incomplete_families.is_empty()
        || prepared.iter().any(|p| !p.broken.is_empty())
}
