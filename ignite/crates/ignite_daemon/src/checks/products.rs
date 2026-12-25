//! Making the build products a family's checks need current, and recording each build (see
//! "Checks" in `docs/ignite.md`).

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use ignite_core::manifest::Family;
use ignite_core::protocol::hub::CompileUnit;
use ignite_core::protocol::{Class, Usage};
use ignite_core::traits::{BuildFor, BuildResult, Error};

use super::{Built, CheckRun, Checks, OpenTree, RunOptions};
use crate::build::{
    OutputLocks, Use, hold_outputs_saying, holders, lock_saying, product_lock, programs,
};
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
            .map(|p| crate::build::whole_exclude(p, graph))
            .unwrap_or_default()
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
            let mut result = if !tree.next_packages.is_empty()
                && !packages.is_empty()
                && products.first() == Some(product)
                && packages != tree.next_packages
            {
                ctx.builds
                    .ensure_pair(&tree.id, product, packages, &tree.next_packages, &who.who)
            } else {
                ctx.builds.ensure_for(&tree.id, product, packages, &who.who)
            };
            if retries_not_at_fault(&who.who, &result) {
                // A tip or train round that left the family unlisted would hold back the whole
                // round, though nothing says the inputs fail: a daemon restart left a build it
                // could not publish, for one. Build once more, queueing behind the reader.
                let again = BuildFor {
                    retry_failure: true,
                    ..who.who.clone()
                };
                result = ctx.builds.ensure_for(&tree.id, product, packages, &again);
            }
            match result {
                // Hashing the product's inputs, or waiting for another build that writes its
                // outputs, which then left it current.
                BuildResult::Current => {
                    run.slow(ctx, format!("finding {product} current"), asked);
                }
                BuildResult::Built { usage, units } => {
                    run.build_ran(ctx, &usage);
                    run.builds.push(Built {
                        product: product.clone(),
                        wall_s: usage.wall_s,
                        rebuilt: (!units.is_empty() || usage.cpu_s < 1.0)
                            .then(|| crate::build::recompiled(&units)),
                        costliest: crate::build::costliest(&units, super::time_lines::COSTLIEST),
                        cpu_s: usage.cpu_s,
                        queued_s: usage.queued_s,
                    });
                    let reason = self.build_reason(ctx, tree, product, packages, who);
                    self.record_build(ctx, tree, product, &who.who, &usage, units, reason);
                }
                BuildResult::Failed { output, usage } => {
                    run.build_ran(ctx, &usage);
                    // Every family that needs a product gets its remembered failure, which
                    // the run reports once. A build cancelled by a stop did not fail.
                    if !crate::steps::current().is_some_and(|activity| activity.cancelled())
                        && !run.build_failures.iter().any(|(p, _)| p == product)
                    {
                        run.build_failures.push((product.clone(), output.clone()));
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
            (who.class == Class::Tip).then_some(ignite_core::protocol::Outcome::Pass),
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
    /// its last build was made before the product had any.
    Read {
        directories: Vec<String>,
        programs: Vec<(String, Vec<String>)>,
    },
    /// Runs Cargo in these directories, which can replace the products in them.
    Write(Vec<String>),
    /// Compiles, in directories no product declares.
    WriteTree,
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
        if compiles_here || (nextest && needed.is_empty()) {
            Access::WriteTree
        } else if nextest {
            Access::Write(self.declared(needed.iter().flat_map(|p| &p.outputs)))
        } else if needed.is_empty() {
            Access::Other
        } else {
            let live = needed.iter().filter(|p| p.programs.is_empty());
            let copied = needs.iter().filter_map(|name| {
                let product = products.get(name)?;
                (product.uses_build_slot() && !product.programs.is_empty())
                    .then(|| (name.clone(), self.declared(product.read_outputs().iter())))
            });
            Access::Read {
                directories: self.declared(live.flat_map(|p| p.read_outputs())),
                programs: copied.collect(),
            }
        }
    }

    /// Every output directory a product declares that overlaps one of `directories`, so that
    /// a build of a directory inside or around one of them is kept out too.
    fn declared<'a>(&self, directories: impl Iterator<Item = &'a String>) -> Vec<String> {
        let directories: Vec<_> = directories.collect();
        self.settings
            .manifest
            .products
            .values()
            .flat_map(|product| &product.outputs)
            .filter(|output| {
                directories
                    .iter()
                    .any(|directory| crate::build::outputs_overlap(output, directory))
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
    (family.needs.iter()).all(|product| ctx.builds.current(&tree.id, product, &packages))
}

/// What a family's commands hold from before they start until their results are stored.
pub(super) struct Held {
    _outside: Option<File>,
    _room: Option<super::command_room::Admitted>,
    _products: Option<Products>,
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
            _room: room,
            _products: products,
        })
    }
}

pub(super) struct Products {
    // Dropped first, so that no record outlives the locks it describes.
    record: Option<holders::Holding>,
    /// The output directories held, and whether the whole tree is held alone. `None` when the
    /// command holds nothing a build could wait for.
    held: Option<(Vec<String>, bool)>,
    _cleanup: File,
    _outputs: Option<Outputs>,
    _programs: programs::Entered,
}

impl Products {
    /// Records the command as the holder of these products for `family`, so that a build of
    /// the same session that waits for them can name it. `files` gives the tree's files now.
    pub(super) fn record(
        &mut self,
        tree: &Path,
        family: &str,
        files: impl FnOnce() -> Option<String>,
    ) {
        if let Some((directories, alone)) = &self.held {
            self.record = holders::record(tree, family, directories, *alone, files);
        }
    }
}

/// What [`hold_access`] took.
struct Taken {
    outputs: Option<Outputs>,
    snapshots: Vec<programs::Snapshot>,
    held: Option<(Vec<String>, bool)>,
}

/// The locks on what a command reads or replaces.
enum Outputs {
    Named { _locks: OutputLocks },
    Tree { _lock: File },
}

/// Holds what a command with `access` uses. The snapshots come first: a command that waits for a
/// directory then already holds the programs that were current when it asked.
fn hold_access(
    tree: &Path,
    access: &Access,
    files: &dyn Fn() -> Option<String>,
) -> io::Result<Taken> {
    let mut snapshots = Vec::new();
    let mut held = None;
    let mut named = |directories: &[String], how| {
        let saying = || holders::own_wait(tree, Some(directories), files);
        let locks = hold_outputs_saying(tree, directories, how, &saying)?;
        held = Some((directories.to_vec(), false));
        Ok(Some(Outputs::Named { _locks: locks }))
    };
    let outputs: io::Result<_> = match access {
        Access::Other => Ok(None),
        Access::Read {
            directories,
            programs: copied,
        } => {
            let mut read = directories.clone();
            for (product, live) in copied {
                match programs::hold(tree, product)? {
                    Some(snapshot) => snapshots.push(snapshot),
                    None => read.extend(live.iter().cloned()),
                }
            }
            // With no directory left this still shares the tree's lock, which a raw Cargo
            // command takes alone.
            named(&read, Use::Read)
        }
        Access::Write(directories) => named(directories, Use::Replace),
        Access::WriteTree => {
            let lock = product_lock(tree)?;
            lock_saying(&lock, &|| holders::own_wait(tree, None, files))?;
            held = Some((Vec::new(), true));
            Ok(Some(Outputs::Tree { _lock: lock }))
        }
    };
    Ok(Taken {
        outputs: outputs?,
        snapshots,
        held,
    })
}

// A check obtains its products before taking a shared tree lock. If a cleanup
// invalidated that promise in the meantime, ask again while the check can still build.
pub(super) fn hold_build_products<E>(
    tree: &Path,
    needs: &[String],
    access: &Access,
    files: &dyn Fn() -> Option<String>,
    mut prepare: impl FnMut() -> std::result::Result<(), E>,
    failure: impl Fn(io::Error) -> E,
) -> std::result::Result<Option<Products>, E> {
    if (needs.is_empty() && *access == Access::Other) || !tree.is_dir() {
        prepare()?;
        return Ok(None);
    }
    let lock = crate::trees::command_lock(tree).map_err(&failure)?;
    let mut generation = lock.metadata().map_err(&failure)?.len();
    for _ in 0..3 {
        prepare()?;
        let taken = hold_access(tree, access, files).map_err(&failure)?;
        lock.lock_shared().map_err(&failure)?;
        let current = lock.metadata().map_err(&failure)?.len();
        if current == generation {
            return Ok(Some(Products {
                record: None,
                held: taken.held,
                _cleanup: lock,
                _outputs: taken.outputs,
                _programs: programs::enter(taken.snapshots),
            }));
        }
        generation = current;
        lock.unlock().map_err(&failure)?;
    }
    Err(failure(io::Error::other(
        "build outputs were cleared during each attempt to prepare this check",
    )))
}

#[test]
fn hold_build_products_separates_consumers_compilers_and_environment_only_checks() {
    let root = ignite_core::test_files::temp_dir()
        .join(format!("check-output-lock-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let hold = |access: &Access| {
        let needs = ["product".to_owned()];
        hold_build_products(&root, &needs, access, &|| None, || Ok(()), |e| e)
            .unwrap()
            .unwrap()
    };
    let probe = product_lock(&root).unwrap();
    let blocked = |result| matches!(result, Err(std::fs::TryLockError::WouldBlock));
    let read = || Access::Read {
        directories: vec!["out".to_owned()],
        programs: Vec::new(),
    };
    let reader = hold(&read());
    let reader_too = hold(&read());
    assert!(blocked(probe.try_lock()));
    drop((reader, reader_too));
    let compiler = hold(&Access::WriteTree);
    assert!(blocked(probe.try_lock_shared()));
    let _environment = hold(&Access::Other);
    drop(compiler);
    probe.try_lock().unwrap();
}

/// A command that runs a product's programs holds their snapshot and no output directory. It
/// still keeps out a raw Cargo command, which could write anywhere and takes the whole tree.
#[test]
fn a_reader_of_a_snapshot_keeps_out_only_raw_cargo_commands() {
    use crate::build::hold_outputs;
    let root = ignite_core::test_files::temp_dir()
        .join(format!("check-programs-lock-{}", std::process::id()));
    std::fs::create_dir_all(root.join("out")).unwrap();
    let tool = format!("out/tool{}", std::env::consts::EXE_SUFFIX);
    std::fs::write(root.join(tool), "first").unwrap();
    let access = Access::Read {
        directories: Vec::new(),
        programs: vec![("product".to_owned(), vec!["out".to_owned()])],
    };
    let hold = || {
        hold_build_products(
            &root,
            &["product".to_owned()],
            &access,
            &|| None,
            || Ok(()),
            |e: io::Error| e,
        )
        .unwrap()
        .unwrap()
    };
    let raw = product_lock(&root).unwrap();
    let blocked = |result| matches!(result, Err(std::fs::TryLockError::WouldBlock));

    // Without a snapshot the command reads the live directory and is told of no copy.
    let live = hold();
    assert!(programs::variable().is_none());
    drop(live);

    let hash = "ab".repeat(32).parse().unwrap();
    programs::publish(&root, "product", &hash, &["out/tool".to_owned()]).unwrap();
    let reader = hold();
    assert!(programs::variable().is_some());
    // This would wait for ever if the reader held the directory.
    drop(hold_outputs(&root, &["out".to_owned()], Use::Replace).unwrap());
    assert!(blocked(raw.try_lock()));
    drop(reader);
    raw.try_lock().unwrap();
}
