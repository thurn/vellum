//! Making the build products a family's checks need current, and recording each build (see
//! "Checks" in `docs/ignite.md`).

use std::fs::File;
use std::path::PathBuf;

use ignite_core::manifest::Family;
use ignite_core::protocol::hub::CompileUnit;
use ignite_core::protocol::{Class, Outcome, Usage};
use ignite_core::traits::{BuildFor, BuildResult, Error};
use ignite_store::local::builds;

use super::holds::{Products, hold_build_products};
use super::{Built, CheckRun, Checks, OpenTree, RunOptions};
use crate::build::{outputs_overlap, shared_crates};
use crate::server::Context;

/// A mixed batch still needs the wrapper and all its products. Only the named tests
/// are known to work without it. Keep the original family for hashing their results.
pub(super) fn direct_runner(
    family: &Family,
    options: &RunOptions,
    pending: &[super::Keyed],
) -> Option<Family> {
    if !family.gate_inputs_direct_nextest
        || options.stage != super::RunStage::Gate
        || !pending.iter().all(|item| {
            family
                .gate_inputs
                .keys()
                .any(|prefix| item.listed.check.as_str().starts_with(prefix))
        })
    {
        return None;
    }
    Some(Family {
        run: Some(family.direct_nextest()?.to_owned()),
        needs: family.list_needs.clone()?,
        ..family.clone()
    })
}

pub(super) struct BuildRequest {
    pub(super) who: BuildFor,
    recheck: bool,
}

/// Whom a command's builds are for: its class, ticket, session and reserve, and the family that
/// needs them when one does. A run that ignores cached results (`--rerun`) also builds again
/// where a failure is remembered.
pub(super) fn build_for(options: &RunOptions, family: Option<&str>) -> BuildRequest {
    BuildRequest {
        recheck: options.rerun || options.verb == "replay",
        who: BuildFor {
            class: options.class,
            ticket: options.ticket.clone().or_else(crate::steps::ticket),
            session: options.session.clone(),
            retry_failure: options.rerun,
            reserve: options.reserve,
            sweep_cores: crate::steps::sweep_cores(),
            family: family.map(str::to_owned),
        },
    }
}

/// Whether a tip-class build that ended with `result` is asked for once more: it failed with a
/// record that says the change is not at fault, and the work was not asked to stop.
fn retries_not_at_fault(who: &BuildFor, result: &BuildResult) -> bool {
    who.class == Class::Tip
        && crate::build::repair::not_at_fault(result)
        && !crate::steps::current().is_some_and(|activity| activity.cancelled())
}

impl Checks {
    /// Run the same product path for a scheduled exploration as for a named check.
    /// A cache hit emits no build record.
    pub(crate) fn audit_builds(
        &self,
        ctx: &Context,
        tree: &ignite_core::ids::TreeId,
        family: &str,
        products: &[String],
    ) -> ignite_core::traits::Result<()> {
        let (checks, tree) = self.open(ctx, tree)?;
        let options = crate::idle::audit_options();
        let who = build_for(&options, Some(family));
        checks
            .build_products(ctx, &tree, products, &[], &who, &mut CheckRun::default())
            .map_err(|(name, output)| {
                ignite_core::traits::Error::Io(format!(
                    "audit build {name} failed. See {}",
                    output.display()
                ))
            })
    }

    /// Where cargo-nextest runs: the directory of the first product the family needs.
    pub(super) fn nextest_dir(&self, tree: &OpenTree, family: &Family) -> PathBuf {
        family
            .needs
            .first()
            .and_then(|n| self.settings.manifest.products.get(n))
            .and_then(|p| p.dir.as_deref())
            .map_or_else(|| tree.path.clone(), |dir| tree.path.join(dir))
    }

    /// The packages a `nextest` family's command selects to list or run the checks of
    /// `packages`: those the build of the first product it needs selects for them
    /// ([`ignite_core::traits::Builds::selected`]), so the command compiles nothing that build
    /// did not. None, standing for the whole workspace, when `packages` is empty.
    pub(super) fn selected(
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        packages: &[String],
    ) -> Vec<String> {
        match family.needs.first() {
            Some(product) if !packages.is_empty() => {
                ctx.builds.selected(&tree.id, product, packages)
            }
            _ => Vec::new(),
        }
    }

    /// The packages a `nextest` family's whole-workspace command leaves out: those a whole
    /// build of the first product it needs leaves out, so it selects what that build selects.
    pub(super) fn nextest_exclude(
        &self,
        family: &Family,
        graph: &ignite_core::inputs::CrateGraph,
    ) -> Vec<String> {
        family
            .needs
            .first()
            .and_then(|n| self.settings.manifest.products.get(n))
            .map_or_default(|p| crate::build::whole_exclude(p, graph))
    }

    /// Whether another tree on this machine already holds `product` as built from the inputs that
    /// `tree` now holds it at. Such a build was made for a second request and not for changed
    /// inputs, which every other reason stands for.
    fn repeats_build(&self, tree: &OpenTree, product: &str, packages: &[String]) -> bool {
        let Ok(packages) = serde_json::to_string(packages) else {
            return false;
        };
        let rows = builds::all(&self.cache.conn()).unwrap_or_default();
        let mut held = rows.iter().filter(|row| {
            row.product == product && row.packages == packages && row.outcome == builds::HELD
        });
        let own = held.clone().find(|row| row.tree == tree.id.as_str());
        own.is_some_and(|own| held.any(|row| row.tree != own.tree && row.hash == own.hash))
    }

    /// Explain the planner's original request, even if the build manager
    /// later chooses a whole-workspace build to reuse dependency features.
    fn build_reason(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        product: &str,
        packages: &[String],
        request: &BuildRequest,
    ) -> &'static str {
        use ignite_core::traits::Reserve;
        if matches!(
            request.who.reserve,
            Some(Reserve::Audit | Reserve::Container)
        ) {
            return "audit";
        }
        if request.who.class == Class::Tip {
            return "tip-candidate";
        }
        if request.recheck {
            return "recheck";
        }
        if !packages.is_empty() {
            let changed = super::verbs::changed_paths(self, ctx, tree).unwrap_or_default();
            if changed.iter().any(|path| {
                matches!(ignite_core::inputs::area(path, &tree.graph), ignite_core::inputs::Area::Package(name) if packages.contains(&name))
            }) {
                return "edited-package";
            }
        }
        let manifest = &self.settings.manifest;
        if packages.is_empty()
            && (request
                .who
                .family
                .as_ref()
                .and_then(|name| manifest.families.get(name))
                .is_some_and(|declared| declared.family.builds)
                || manifest
                    .products
                    .get(product)
                    .is_some_and(|p| p.build.split_whitespace().any(|arg| arg == "check")))
        {
            return "workspace-typecheck";
        }
        "downstream-check"
    }

    /// Makes each product the family needs current. `Err` holds a failed build's output.
    pub(super) fn build(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        packages: &[String],
        who: &BuildRequest,
        run: &mut CheckRun,
    ) -> std::result::Result<(), PathBuf> {
        self.build_products(ctx, tree, &family.needs, packages, who, run)
            .map_err(|(_, output)| output)
    }

    /// Makes each of `products` current, in the class of the command `who` names and charged
    /// to its ticket and session. Each product built is sent to the hub as a record of verb
    /// `build` with its compile units, so which crates a build recompiled can be read later.
    /// `Err` holds the failed product's name and build output.
    ///
    /// The build manager gives the build's usage to one caller. Other families that joined it
    /// can use the outputs and report their wait on the `slow` line.
    pub(super) fn build_products(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        products: &[String],
        packages: &[String],
        who: &BuildRequest,
        run: &mut CheckRun,
    ) -> std::result::Result<(), (String, PathBuf)> {
        for product in products {
            let asked = super::time_lines::Stopwatch::start(ctx);
            let _underway = self.asking_for(&tree.id, product);
            // Nextest selects packages from its first product. Other prerequisites, such
            // as tools used by the runner, have no part in the combined build.
            let ensure = |request: &BuildFor| {
                if let Some(tests) = request
                    .family
                    .as_deref()
                    .and_then(|name| tree.tests_for(name, packages))
                    .filter(|selection| selection.product == *product)
                {
                    ctx.builds
                        .ensure_tests(&tree.id, product, packages, &tests.targets, request)
                } else {
                    ctx.builds.ensure_for(&tree.id, product, packages, request)
                }
            };
            let mut result = if !tree.next_packages.is_empty()
                && !packages.is_empty()
                && products.first() == Some(product)
                && packages != tree.next_packages
            {
                ctx.builds
                    .ensure_pair(&tree.id, product, packages, &tree.next_packages, &who.who)
            } else {
                ensure(&who.who)
            };
            if retries_not_at_fault(&who.who, &result) {
                // A tip or train round that left the family unlisted would hold back the whole
                // round, though nothing says the inputs fail: a daemon restart left a build it
                // could not publish, for one. Build once more, queueing behind the reader.
                let again = BuildFor {
                    retry_failure: true,
                    ..who.who.clone()
                };
                result = ensure(&again);
            }
            match result {
                // Hashing the product's inputs, or waiting for another build that writes its
                // outputs, which then left it current.
                BuildResult::Current => {
                    run.slow(ctx, format!("finding {product} current"), asked);
                }
                BuildResult::Built { usage, units } => {
                    run.build_ran(ctx, &usage);
                    if crate::land::publish::is_cloud(ctx)
                        && let Some(declared) = self.settings.manifest.products.get(product)
                        && let Some(reason) = crate::trees::rebuild_reason(
                            &tree.path,
                            product,
                            declared,
                            packages,
                            &tree.graph,
                            &units,
                        )
                    {
                        eprintln!("ignite: {product} recompiled after unpacking: {reason}");
                    }
                    run.builds.push(Built {
                        product: product.clone(),
                        wall_s: usage.wall_s,
                        rebuilt: (!units.is_empty() || usage.cpu_s < 1.0)
                            .then(|| crate::build::recompiled(&units)),
                        costliest: crate::build::costliest(&units, super::time_lines::COSTLIEST),
                        cpu_s: usage.cpu_s,
                        queued_s: usage.queued_s,
                    });
                    let reason = match self.build_reason(ctx, tree, product, packages, who) {
                        kept @ ("audit" | "tip-candidate") => kept,
                        _ if self.repeats_build(tree, product, packages) => "repeated-inputs",
                        changed => changed,
                    };
                    let passed = (who.who.class == Class::Tip).then_some(Outcome::Pass);
                    self.record_build(ctx, tree, product, &who.who, &usage, units, reason, passed);
                }
                BuildResult::Failed { output, usage } => {
                    run.build_ran(ctx, &usage);
                    // Every family that needs a product gets its remembered failure, which
                    // the run reports once. A build cancelled by a stop did not fail.
                    if !super::time_lines::ended_early() {
                        // A remembered failure, or one that another family's request already
                        // reported, ran nothing for this request and has no time.
                        if who.who.class == Class::Land && usage.wall_s > 0.0 {
                            let reason = self.build_reason(ctx, tree, product, packages, who);
                            let failed = Some(Outcome::Fail);
                            let units = Vec::new();
                            self.record_build(
                                ctx, tree, product, &who.who, &usage, units, reason, failed,
                            );
                        }
                        if !run.build_failures.iter().any(|(p, _)| p == product) {
                            run.build_failures.push((product.clone(), output.clone()));
                        }
                        tree.halt();
                    }
                    return Err((product.clone(), output));
                }
            }
        }
        Ok(())
    }

    /// Sends the hub a record of verb `build-skipped`, with no usage, for each of `products`
    /// that is not current in the tree: a build that `family` would have made to be listed,
    /// and did not make because the result cache already answered every check it was asked
    /// for. The record carries the reason the build would have had, so the build report can
    /// set the builds skipped beside those made (`ignite_store`'s `build_report`). Another
    /// family may still build the product later in the same command, and that build is
    /// recorded as usual.
    pub(super) fn record_skipped_builds(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &str,
        products: &[String],
        options: &RunOptions,
    ) {
        let request = build_for(options, Some(family));
        for product in products {
            if ctx.builds.current(&tree.id, product, &[]) {
                continue;
            }
            let reason = self.build_reason(ctx, tree, product, &[], &request);
            let record = RunOptions {
                verb: "build-skipped".to_owned(),
                class: request.who.class,
                stage: crate::checks::stage_of(request.who.class),
                rerun: false,
                ticket: request.who.ticket.clone(),
                session: request.who.session.clone(),
                reserve: None,
            };
            self.record(
                ctx,
                tree,
                product,
                &record,
                &Usage::default(),
                "build-skipped",
                false,
                Some((reason, Some(family))),
                None,
                Vec::new(),
            );
        }
    }

    /// Sends the hub a record of one product's build, verb `build` and the product as its
    /// family, holding the build's compile units.
    #[allow(clippy::too_many_arguments)]
    fn record_build(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        product: &str,
        who: &BuildFor,
        usage: &Usage,
        compile_units: Vec<CompileUnit>,
        reason: &str,
        outcome: Option<Outcome>,
    ) {
        let options = RunOptions {
            verb: "build".to_owned(),
            class: who.class,
            stage: crate::checks::stage_of(who.class),
            rerun: false,
            ticket: who.ticket.clone(),
            session: who.session.clone(),
            reserve: None,
        };
        self.record(
            ctx,
            tree,
            product,
            &options,
            usage,
            "build",
            false,
            Some((reason, who.family.as_deref())),
            outcome,
            compile_units,
        );
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Access {
    /// Only non-Cargo products, such as a Python environment.
    Other,
    /// Reads the products in `directories`, and runs those in `programs` from their snapshots.
    /// Each of these is a product with the directories to read when it has no snapshot, as when
    /// its last build was made before the product had any. `crates` are shared directories of
    /// compiled crates that builds of other products may still add to while this command reads.
    Read {
        directories: Vec<String>,
        crates: Vec<String>,
        programs: Vec<(String, Vec<String>)>,
    },
    /// Runs Cargo in `directories`, which can replace the products in them. While the products
    /// are current it compiles nothing, and then only reads those in `crates`: directories of
    /// compiled crates that products with other artifacts use too. Any needed product that
    /// publishes `programs` is held by its snapshot so `IGNITE_PROGRAMS` points at the build
    /// matching this tree instead of a stale binary left in the live output directory after a
    /// snapshot restore.
    Cargo {
        directories: Vec<String>,
        crates: Vec<String>,
        programs: Vec<String>,
    },
    /// Compiles in the adapter. An unknown scope needs exclusive access to all outputs. The
    /// needed products' `programs` are held by their snapshots, as for `Cargo`: a snapshot
    /// shared from another tree leaves no copy in this tree's output directory.
    ///
    /// `gives_back` names those of `directories` that no needed product uses, each with the
    /// adapter outputs that overlap it. The command may give such a directory back before it
    /// ends, once it has finished with all of those (see [`super::holds::DONE_ENV`]).
    Write {
        directories: Option<Vec<String>>,
        gives_back: Vec<(String, Vec<String>)>,
        programs: Vec<String>,
    },
}

impl Access {
    /// Whether the command always holds an output directory that a build may want to replace.
    pub(super) fn reads_directories(&self) -> bool {
        matches!(self, Self::Read { directories, .. } if !directories.is_empty())
    }
}

impl Checks {
    /// How a command of `family` that uses `needs` holds the tree's products. A family that
    /// compiles only inside a resource it holds (`[checks] compile_inside`) is treated like
    /// one that compiles nothing: a benchmark guest that builds the app in its own target
    /// directory once held every product in the tree for the eight minutes it ran, and every
    /// build of the round waited for it.
    pub(super) fn product_access(
        &self,
        outputs: &ignite_core::config::CheckOutputs,
        family: &Family,
        needs: &[String],
    ) -> Access {
        let compiles_here =
            family.compiles_in_adapter && !outputs.compiles_inside(&family.resources);
        let products = &self.settings.manifest.products;
        let needed: Vec<_> = needs
            .iter()
            .filter_map(|name| products.get(name))
            .filter(|product| product.uses_build_slot())
            .collect();
        // Nextest runs Cargo again even when the requested packages are warm.
        let nextest = matches!(family.adapter, ignite_core::manifest::Adapter::Nextest);
        let published: Vec<String> = needs
            .iter()
            .filter(|name| {
                products
                    .get(name.as_str())
                    .is_some_and(|p| p.uses_build_slot() && !p.programs.is_empty())
            })
            .cloned()
            .collect();
        if compiles_here && !family.adapter_outputs.is_empty() {
            let read: Vec<&String> = needed.iter().flat_map(|p| &p.outputs).collect();
            let written = &family.adapter_outputs;
            let directories = self.declared(written.iter().chain(read.iter().copied()));
            let gives_back = directories
                .iter()
                .filter(|dir| !read.iter().any(|output| outputs_overlap(output, dir)))
                .map(|dir| {
                    let users = written.iter().filter(|output| outputs_overlap(output, dir));
                    (dir.clone(), users.cloned().collect())
                })
                .collect();
            Access::Write {
                directories: Some(directories),
                gives_back,
                programs: published,
            }
        } else if compiles_here || (nextest && needed.is_empty()) {
            Access::Write {
                directories: None,
                gives_back: Vec::new(),
                programs: published,
            }
        } else if nextest {
            Access::Cargo {
                directories: self.declared(needed.iter().flat_map(|p| &p.outputs)),
                crates: shared_crates(
                    &needed
                        .iter()
                        .map(|p| p.outputs.as_slice())
                        .collect::<Vec<_>>(),
                ),
                programs: published,
            }
        } else if needed.is_empty() {
            Access::Other
        } else {
            let live: Vec<_> = needed
                .iter()
                .filter(|p| p.programs.is_empty())
                .copied()
                .collect();
            let copied = needs.iter().filter_map(|name| {
                let product = products.get(name)?;
                (product.uses_build_slot() && !product.programs.is_empty())
                    .then(|| (name.clone(), self.declared(product.read_outputs().iter())))
            });
            let crates = shared_crates(
                &needed
                    .iter()
                    .map(|p| p.outputs.as_slice())
                    .collect::<Vec<_>>(),
            );
            Access::Read {
                directories: self.declared(live.iter().flat_map(|p| p.read_outputs())),
                crates,
                programs: copied.collect(),
            }
        }
    }

    /// Declared outputs overlapping `directories`, so a writer of a parent or child directory
    /// cannot enter while a check uses them.
    fn declared<'a>(&self, directories: impl Iterator<Item = &'a String>) -> Vec<String> {
        let directories: Vec<_> = directories.collect();
        let manifest = &self.settings.manifest;
        manifest
            .products
            .values()
            .flat_map(|product| &product.outputs)
            .chain(manifest.adapter_outputs())
            .filter(|output| {
                directories
                    .iter()
                    .any(|directory| outputs_overlap(output, directory))
            })
            .cloned()
            .collect()
    }
}

/// Whether `pending` can run now without compiling anything: every product `family` needs is
/// current for them, and its commands compile nothing themselves.
pub(super) fn runs_without_build(
    ctx: &Context,
    tree: &OpenTree,
    family: &Family,
    pending: &[super::Keyed],
) -> bool {
    let nextest = matches!(family.adapter, ignite_core::manifest::Adapter::Nextest);
    if family.builds || family.compiles_in_adapter || (nextest && family.needs.is_empty()) {
        return false;
    }
    let packages = super::execute::packages_for(pending);
    all_current(ctx, tree, &family.needs, &packages)
}

/// Whether the tree holds every product of `needs`, built for `packages` from its files now.
pub(super) fn all_current(
    ctx: &Context,
    tree: &OpenTree,
    needs: &[String],
    packages: &[String],
) -> bool {
    (needs.iter()).all(|product| ctx.builds.current(&tree.id, product, packages))
}

/// Release the products after the last command, before storing results.
pub(super) struct Held {
    _outside: Option<File>,
    pub(super) products: Option<Products>,
    room: Option<super::command_room::Admitted>,
}

impl Held {
    pub(super) fn release_products_and_room(&mut self) {
        drop(self.products.take());
        drop(self.room.take());
    }
}

impl Checks {
    /// Makes disk room and the needed products for the commands of `family` that run `pending`.
    /// Room comes first, because a command that holds the tree keeps it from being cleaned.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hold_for_commands(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        pending: &[super::Keyed],
        options: &RunOptions,
        run: &mut CheckRun,
        stop: Option<super::execute::Stop<'_>>,
    ) -> Result<Held, Error> {
        let stopped = || super::execute::stopped(stop);
        let room = self.admit_commands(ctx, tree, name, family, &stopped)?;
        let outside = self.run_before_family(&tree.id, name)?;
        let packages = super::execute::packages_for(pending);
        let mut products = hold_build_products(
            &tree.path,
            &family.needs,
            &self.product_access(&ctx.config.checks, family, &family.needs),
            &|| ctx.git.tree_id(&tree.path).ok(),
            &stopped,
            &|| all_current(ctx, tree, &family.needs, &packages),
            || {
                let who = build_for(options, Some(name));
                self.build(ctx, tree, family, &packages, &who, run)
                    .map_err(|_| Error::Io(super::BUILD_FAILED.to_owned()))
            },
            Error::from,
        )?;
        if let Some(products) = &mut products {
            products.record(&tree.path, name, || tree.files(ctx));
        }
        Ok(Held {
            _outside: outside,
            products,
            room,
        })
    }
}

/// The engine's and the client's tests share only the crates. A product with one directory, or
/// whose crates are another product's artifacts, leaves nothing to share.
#[test]
fn only_a_directory_of_crates_beside_other_artifacts_is_shared() {
    let product = |outputs: &[&str]| -> Vec<String> {
        outputs.iter().map(|output| (*output).to_owned()).collect()
    };
    let engine = product(&["target", "engine/target/debug"]);
    let programs = product(&["target", "engine/target/release"]);
    let alone = product(&["tool/target"]);
    let within = product(&["other", "target/tools"]);
    let whole = product(&["target"]);
    assert_eq!(shared_crates(&[&engine]), ["target"]);
    assert_eq!(shared_crates(&[&engine, &programs]), ["target"]);
    assert!(shared_crates(&[&alone]).is_empty());
    assert!(shared_crates(&[&engine, &whole]).is_empty());
    assert_eq!(shared_crates(&[&engine, &within]), ["other"]);
}
