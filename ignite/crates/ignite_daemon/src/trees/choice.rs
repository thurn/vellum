//! Which build directories a ticket will want, from the files it names.
//!
//! A tree keeps each build product's output directories between tickets (`TreeConfig::keep`).
//! A ticket that names a file under the directory holding one of them, such as a file of a Cargo
//! workspace for that workspace's `target`, will build there. A tree that lacks that directory
//! builds it from nothing: a ticket on the second Cargo workspace was given the tree nearest the
//! tip, which had never built that workspace, and its first build compiled 77 crates for ten
//! minutes while six other free trees held a build of it.
//!
//! What a tree keeps and prebuilds comes from the manifests' products, and changes when the daemon
//! reads changed manifests ([`TreeConfig::reload`]).
//!
//! A lease prebuilds the products beside the ticket's files first ([`TreeConfig::prebuild_order`]).
//! The products were built in name order, so on 2026-11-19 a ticket that changed only the second
//! workspace had its tree build three products of the first, two of them optimized, before its
//! own workspace's tests. Its landing, a few minutes later, ran its express commands for 165 s
//! on 2 cores; with that workspace's test build current, the same commands took 32 to 37 s
//! after a one-file edit under similar load.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ignite_core::manifest::{InputPattern, Manifest, Stage};

use super::TreeConfig;

/// What [`TreeConfig::products`] finds: the directories a reset keeps, the products prebuilt
/// and each prebuilt product's output directories.
type Products = (Vec<String>, Vec<String>, BTreeMap<String, Vec<String>>);

impl TreeConfig {
    /// What a reset keeps and which products are prebuilt, from the products of `manifest`.
    pub(super) fn products(manifest: &Manifest) -> Products {
        let keep: BTreeSet<String> = manifest
            .products
            .values()
            .flat_map(|product| product.outputs.iter())
            .map(|dir| dir.trim_matches('/').to_owned())
            .collect();
        let gate_products: BTreeSet<&str> = manifest
            .families
            .values()
            .filter(|declared| declared.family.stage == Stage::Gate)
            .flat_map(|declared| {
                declared
                    .family
                    .needs
                    .iter()
                    .chain(declared.family.list_needs.iter().flatten())
            })
            .map(String::as_str)
            .collect();
        let outputs: BTreeMap<String, Vec<String>> = manifest
            .products
            .iter()
            .filter(|(name, product)| {
                (manifest.families.is_empty() || gate_products.contains(name.as_str()))
                    && product.inputs.iter().any(|input| {
                        matches!(
                            input,
                            InputPattern::Crate(_)
                                | InputPattern::CrateLib(_)
                                | InputPattern::CrateClosure
                        )
                    })
            })
            .map(|(name, product)| {
                let dirs = product.outputs.iter();
                (
                    name.clone(),
                    dirs.map(|d| d.trim_matches('/').to_owned()).collect(),
                )
            })
            .collect();
        let prebuild = outputs.keys().cloned().collect();
        (keep.into_iter().collect(), prebuild, outputs)
    }

    /// Each family's prebuild products: those of `prebuild` that it needs to list or run its
    /// checks. A family that needs none is left out.
    pub(super) fn family_prebuilds(
        manifest: &Manifest,
        prebuild: &[String],
    ) -> BTreeMap<String, Vec<String>> {
        manifest
            .families
            .iter()
            .map(|(name, declared)| {
                let family = &declared.family;
                let needed = family
                    .needs
                    .iter()
                    .chain(family.list_needs.iter().flatten())
                    .collect::<BTreeSet<_>>();
                let products = prebuild
                    .iter()
                    .filter(|product| needed.contains(product))
                    .cloned()
                    .collect::<Vec<_>>();
                (name.clone(), products)
            })
            .filter(|(_, products)| !products.is_empty())
            .collect()
    }

    /// Each prebuild product's working directory (`product.dir`), when non-empty.
    pub(super) fn prebuild_dirs(
        manifest: &Manifest,
        prebuild: &[String],
    ) -> BTreeMap<String, String> {
        prebuild
            .iter()
            .filter_map(|name| {
                let dir = manifest
                    .products
                    .get(name)?
                    .dir
                    .as_deref()?
                    .trim_matches('/');
                (!dir.is_empty()).then(|| (name.clone(), dir.to_owned()))
            })
            .collect()
    }

    /// Forced-path patterns declared by gate families that need each prebuild product:
    /// `always_when`, `zero_extra_builds_always_when`, `gate_inputs`, and `gate_list_paths`
    /// when `own_inputs_run_in_gate` is set.
    pub(super) fn prebuild_triggers(
        manifest: &Manifest,
        prebuild: &[String],
    ) -> BTreeMap<String, Vec<String>> {
        let prebuild_set: BTreeSet<&str> = prebuild.iter().map(String::as_str).collect();
        let mut triggers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for declared in manifest.families.values() {
            let family = &declared.family;
            if family.stage != Stage::Gate {
                continue;
            }
            let mut patterns: BTreeSet<String> = BTreeSet::new();
            if family.always && !family.always_when.is_empty() {
                patterns.extend(family.always_when.iter().cloned());
            }
            if let Some(paths) = &family.zero_extra_builds_always_when {
                patterns.extend(paths.iter().cloned());
            }
            for paths in family.gate_inputs.values() {
                patterns.extend(paths.iter().cloned());
            }
            if family.own_inputs_run_in_gate {
                patterns.extend(family.gate_list_paths.iter().cloned());
            }
            if patterns.is_empty() {
                continue;
            }
            for product in family
                .needs
                .iter()
                .chain(family.list_needs.iter().flatten())
            {
                if prebuild_set.contains(product.as_str()) {
                    triggers
                        .entry(product.clone())
                        .or_default()
                        .extend(patterns.iter().cloned());
                }
            }
        }
        triggers
            .into_iter()
            .map(|(product, patterns)| (product, patterns.into_iter().collect()))
            .collect()
    }

    pub(super) fn compiled_outputs(manifest: &Manifest) -> BTreeSet<String> {
        manifest
            .products
            .values()
            .filter(|product| product.uses_build_slot())
            .flat_map(|product| product.outputs.iter().cloned())
            .collect()
    }

    /// Takes what a reset keeps and which products are prebuilt from `manifest`, for every clone.
    pub fn reload(&self, manifest: &Manifest) {
        let (keep, prebuild, outputs) = Self::products(manifest);
        self.keep.set(keep);
        self.family_prebuilds
            .set(Self::family_prebuilds(manifest, &prebuild));
        self.prebuild_dirs
            .set(Self::prebuild_dirs(manifest, &prebuild));
        self.prebuild_triggers
            .set(Self::prebuild_triggers(manifest, &prebuild));
        self.prebuild.set(prebuild);
        self.prebuild_outputs.set(outputs);
        self.compiled_outputs.set(Self::compiled_outputs(manifest));
    }

    /// The prebuild products in the order a lease for a ticket naming `files` builds them: first
    /// those that write a workspace-local directory beside the files, then those whose gate
    /// families have forced-path triggers matching the files, then those matching a shared root
    /// output directory, then the rest, each group in name order.
    pub fn prebuild_order(&self, files: &[String]) -> Vec<String> {
        let mut ordered = self.prebuild.get().as_ref().clone();
        let ranks = self.prebuild_ranks(files);
        ordered.sort_by_key(|product| ranks.get(product).copied().unwrap_or(3));
        ordered
    }

    /// The products a lease prebuilds for a ticket that names `files` and the check `families`
    /// it repairs (`check:<family>` labels and the like), in [`TreeConfig::prebuild_order`].
    ///
    /// - With `families`, the prebuild products those families need. A regression ticket names
    ///   the failing check and no files, and its session runs that check first.
    /// - Otherwise, with `files`, only the products whose workspace-local output directories lie
    ///   beside `files` or whose gate families declare forced-path triggers matching `files`. A
    ///   shared root output directory alone (such as a workspace-wide `target`) never warms an
    ///   unrelated product.
    /// - With neither, nothing: the session builds what its first command needs.
    pub fn lease_prebuild_products(&self, files: &[String], families: &[String]) -> Vec<String> {
        if !families.is_empty() {
            let needs = self.family_prebuilds.get();
            let wanted: BTreeSet<&String> = families
                .iter()
                .filter_map(|family| needs.get(family))
                .flatten()
                .collect();
            return self
                .prebuild_order(files)
                .into_iter()
                .filter(|product| wanted.contains(product))
                .collect();
        }
        if files.is_empty() {
            return Vec::new();
        }
        let ranks = self.prebuild_ranks(files);
        let mut selected: Vec<String> = self
            .prebuild
            .get()
            .iter()
            .filter(|product| ranks.get(*product).copied().unwrap_or(3) <= 1)
            .cloned()
            .collect();
        selected.sort_by_key(|product| ranks.get(product).copied().unwrap_or(3));
        selected
    }

    /// The products the idle prebuild of a free tree builds: those that a lease would prebuild
    /// ([`TreeConfig::lease_prebuild_products`]) for any of the `ready` tickets, each given as
    /// the files it names and the check families it repairs, in [`TreeConfig::prebuild_order`].
    /// With no ready ticket that needs a product, nothing.
    ///
    /// The idle prebuild used to build every product. In the week to 2026-12-18, 1,147 such
    /// builds cost 84.8 core-hours, and no later command in the tree used 73% of that CPU
    /// before the tree was reset again. A free tree is next leased to a ticket that is ready
    /// now, so what that ticket's lease would prebuild is the best guess at what it will use.
    pub fn idle_prebuild_products(&self, ready: &[(Vec<String>, Vec<String>)]) -> Vec<String> {
        let wanted: BTreeSet<String> = ready
            .iter()
            .flat_map(|(files, families)| self.lease_prebuild_products(files, families))
            .collect();
        self.prebuild_order(&[])
            .into_iter()
            .filter(|product| wanted.contains(product))
            .collect()
    }

    fn prebuild_ranks(&self, files: &[String]) -> BTreeMap<String, u8> {
        let keep = self.keep.get();
        let wanted = wanted(&keep, files);
        let outputs = self.prebuild_outputs.get();
        let dirs = self.prebuild_dirs.get();
        let triggers = self.prebuild_triggers.get();
        self.prebuild
            .get()
            .iter()
            .map(|product| {
                let workspace_local = outputs.get(product).is_some_and(|product_outputs| {
                    let product_dir = dirs.get(product).map(String::as_str);
                    product_outputs.iter().any(|dir| {
                        dir.contains('/')
                            && (wanted.contains(&dir.as_str())
                                || product_dir.is_some_and(|workspace| {
                                    within(dir, workspace)
                                        && files.iter().any(|file| {
                                            within(file, workspace) && !within(file, dir)
                                        })
                                }))
                    })
                });
                let triggered = !workspace_local
                    && triggers.get(product).is_some_and(|patterns| {
                        files.iter().any(|file| {
                            patterns
                                .iter()
                                .any(|pattern| ignite_core::inputs::path_matches(pattern, file))
                        })
                    });
                let rank = if workspace_local {
                    0
                } else if triggered {
                    1
                } else if outputs.get(product).is_some_and(|product_outputs| {
                    product_outputs
                        .iter()
                        .any(|dir| wanted.contains(&dir.as_str()))
                }) {
                    2
                } else {
                    3
                };
                (product.clone(), rank)
            })
            .collect()
    }
}

/// The directories of `keep` that `files` lie beside: those whose parent directory holds one of
/// the files and which no file lies inside. A directory at the root of the checkout is beside
/// every file.
pub(super) fn wanted<'a>(keep: &'a [String], files: &[String]) -> Vec<&'a str> {
    keep.iter()
        .map(String::as_str)
        .filter(|dir| ignite_core::dispatch_pressure::wants_output(dir, files))
        .collect()
}

/// How many of `wanted` are missing or empty in the tree at `root`.
pub(super) fn missing(root: &Path, wanted: &[&str]) -> usize {
    wanted
        .iter()
        .filter(|dir| {
            fs::read_dir(root.join(dir)).map_or(true, |mut entries| entries.next().is_none())
        })
        .count()
}

pub(super) fn within(path: &str, dir: &str) -> bool {
    dir.is_empty()
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
}

type Candidate<'a> = (usize, Option<usize>, &'a ignite_store::local::rows::Tree);

/// A warm build influences only the initial checkout. Actual requests
/// still resolve the full package set and input hash through the manager.
pub(super) fn best<'a, 'b>(
    db: &rusqlite::Connection,
    free: &'a mut [Candidate<'b>],
    request: &super::LeaseRequest,
) -> Option<&'a Candidate<'b>> {
    use ignite_store::local::builds;
    if !request.compiles {
        return free.iter().max_by_key(|entry| {
            (
                entry.1.unwrap_or(usize::MAX),
                std::cmp::Reverse(&entry.2.id),
            )
        });
    }
    let mut warm = BTreeMap::<String, usize>::new();
    if !request.warm.is_empty()
        && let Ok(held) = builds::all(db)
    {
        for b in held {
            if b.outcome == builds::HELD
                && b.built_commit.as_deref() == Some(request.at.as_str())
                && b.packages == "[]"
                && request.warm.contains(&b.product)
            {
                *warm.entry(b.tree).or_default() += 1;
            }
        }
    }
    free.sort_by_key(|(missing, distance, row)| {
        (
            *missing,
            std::cmp::Reverse(warm.get(&row.id).copied().unwrap_or_default()),
            distance.unwrap_or(usize::MAX),
            row.id.clone(),
        )
    });
    free.first()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keep() -> Vec<String> {
        [
            "rust/target",
            "rust/second/target",
            "rust/target/lint",
            "ui/node_modules",
        ]
        .map(String::from)
        .to_vec()
    }

    #[test]
    fn a_file_of_the_second_workspace_wants_its_target_and_the_outer_one() {
        let files = ["rust/second/crates/scene/src/lib.rs".to_owned()];
        assert_eq!(
            wanted(&keep(), &files),
            ["rust/target", "rust/second/target"]
        );
    }

    #[test]
    fn files_elsewhere_want_only_the_directories_beside_them() {
        let files = ["ui/src/app.ts".to_owned(), "docs/notes.md".to_owned()];
        assert_eq!(wanted(&keep(), &files), ["ui/node_modules"]);
        assert!(wanted(&keep(), &[]).is_empty());
    }

    #[test]
    fn a_lease_prebuilds_the_products_beside_the_tickets_files_first() {
        let config = config(&[
            ("cli", "rust/target"),
            ("fuzz", "rust/target"),
            ("tool-tests", "tool/target"),
        ]);
        let tool = ["tool/crates/daemon/src/lib.rs".to_owned()];
        assert_eq!(config.prebuild_order(&tool), ["tool-tests", "cli", "fuzz"]);
        let game = ["rust/crates/kernel/src/lib.rs".to_owned()];
        assert_eq!(config.prebuild_order(&game), ["cli", "fuzz", "tool-tests"]);
        assert_eq!(config.prebuild_order(&[]), ["cli", "fuzz", "tool-tests"]);
    }

    /// A tree configuration whose prebuild products write the directories given.
    fn config(products: &[(&str, &str)]) -> TreeConfig {
        let outputs: BTreeMap<String, Vec<String>> = products
            .iter()
            .map(|(name, dir)| ((*name).to_owned(), vec![(*dir).to_owned()]))
            .collect();
        let keep: BTreeSet<String> = products.iter().map(|(_, dir)| (*dir).to_owned()).collect();
        TreeConfig {
            repo: "repo".into(),
            dir: "repo/trees".into(),
            remote: "origin".to_owned(),
            saved: "ignite/".to_owned(),
            branches: Vec::new(),
            ticket_tree_ceiling: 1,
            landing_trees: 0,
            keep: keep.into_iter().collect::<Vec<_>>().into(),
            prebuild: outputs.keys().cloned().collect::<Vec<_>>().into(),
            compiled_outputs: BTreeSet::from(["out".to_owned()]).into(),
            prebuild_outputs: outputs.into(),
            prebuild_dirs: BTreeMap::new().into(),
            prebuild_triggers: BTreeMap::new().into(),
            family_prebuilds: BTreeMap::new().into(),
            outside_reclaim: None.into(),
            checkout_only: false,
        }
    }

    #[test]
    fn products_excludes_candidate_and_nightly_only_products_from_prebuild() {
        let manifest = ignite_core::manifest::Manifest::from_files(&[(
            std::path::PathBuf::from("checks.toml"),
            r#"
[product.app]
build = "cargo build -p app"
inputs = ["crate-lib:app"]
outputs = ["target", "ui/target"]

[product.headless]
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target"]

[product.nightly-bin]
build = "cargo build -p nightly"
inputs = ["crate:nightly"]
outputs = ["ui/target/nightly"]

[family.gate-check]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.candidate-check]
stage = "candidate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.nightly-check]
stage = "nightly"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["nightly-bin"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]
"#
            .to_owned(),
        )])
        .unwrap();
        let (keep, prebuild, _outputs) = TreeConfig::products(&manifest);
        assert_eq!(prebuild, ["headless"]);
        assert!(keep.contains(&"ui/target/nightly".to_owned()));
        assert!(keep.contains(&"target".to_owned()));
    }

    #[test]
    fn lease_prebuild_products_prefers_workspace_local_outputs_over_shared_root_target() {
        let outputs: BTreeMap<String, Vec<String>> = [
            ("boundary", vec!["target"]),
            ("engine-tests", vec!["target", "engine/target"]),
            ("headless", vec!["target", "ui/target"]),
            ("tool-tests", vec!["tool/target"]),
        ]
        .into_iter()
        .map(|(name, dirs)| {
            (
                name.to_owned(),
                dirs.into_iter().map(String::from).collect(),
            )
        })
        .collect();
        let keep: BTreeSet<String> = outputs.values().flatten().cloned().collect();
        let config = TreeConfig {
            repo: "repo".into(),
            dir: "repo/trees".into(),
            remote: "origin".to_owned(),
            saved: "ignite/".to_owned(),
            branches: Vec::new(),
            ticket_tree_ceiling: 1,
            landing_trees: 0,
            keep: keep.into_iter().collect::<Vec<_>>().into(),
            prebuild: outputs.keys().cloned().collect::<Vec<_>>().into(),
            compiled_outputs: BTreeSet::from(["target".to_owned()]).into(),
            prebuild_outputs: outputs.into(),
            prebuild_dirs: BTreeMap::new().into(),
            prebuild_triggers: BTreeMap::new().into(),
            family_prebuilds: BTreeMap::new().into(),
            outside_reclaim: None.into(),
            checkout_only: false,
        };
        let engine = ["engine/crates/kernel/src/lib.rs".to_owned()];
        assert_eq!(
            config.prebuild_order(&engine),
            ["engine-tests", "boundary", "headless", "tool-tests"]
        );
        assert_eq!(
            config.lease_prebuild_products(&engine, &[]),
            ["engine-tests"]
        );
        let ui = ["ui/crates/hud/src/lib.rs".to_owned()];
        assert_eq!(config.lease_prebuild_products(&ui, &[]), ["headless"]);
    }

    /// A ticket that repairs a check prebuilds what that check's family needs, whatever files it
    /// names, and a ticket that names neither files nor families prebuilds nothing: its session
    /// builds what its first command asks for.
    #[test]
    fn a_lease_prebuilds_what_its_families_need_and_nothing_without_files_or_families() {
        let manifest = ignite_core::manifest::Manifest::from_files(&[(
            std::path::PathBuf::from("checks.toml"),
            r#"
[product.engine-tests]
build = "cargo build -p engine"
inputs = ["crate-closure"]
outputs = ["target", "engine/target"]

[product.headless]
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target"]

[family.engine]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-tests"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]

[family.screens]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]

[family.lint]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list"
run = "run {checks}"
inputs = ["**"]
"#
            .to_owned(),
        )])
        .unwrap();
        let (keep, prebuild, outputs) = TreeConfig::products(&manifest);
        let config = TreeConfig {
            repo: "repo".into(),
            dir: "repo/trees".into(),
            remote: "origin".to_owned(),
            saved: "ignite/".to_owned(),
            branches: Vec::new(),
            ticket_tree_ceiling: 1,
            landing_trees: 0,
            keep: keep.into(),
            family_prebuilds: TreeConfig::family_prebuilds(&manifest, &prebuild).into(),
            prebuild_dirs: TreeConfig::prebuild_dirs(&manifest, &prebuild).into(),
            prebuild_triggers: TreeConfig::prebuild_triggers(&manifest, &prebuild).into(),
            prebuild: prebuild.into(),
            compiled_outputs: BTreeSet::new().into(),
            prebuild_outputs: outputs.into(),
            outside_reclaim: None.into(),
            checkout_only: false,
        };
        let engine = ["engine/crates/kernel/src/lib.rs".to_owned()];
        let families = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            config.lease_prebuild_products(&engine, &families(&["screens"])),
            ["headless"]
        );
        assert_eq!(
            config.lease_prebuild_products(&[], &families(&["screens", "engine"])),
            ["engine-tests", "headless"]
        );
        assert!(
            config
                .lease_prebuild_products(&[], &families(&["lint"]))
                .is_empty()
        );
        assert!(config.lease_prebuild_products(&[], &[]).is_empty());
        // An idle prebuild builds what the ready tickets' leases would, together, in name order.
        let ready = [
            (Vec::new(), families(&["screens"])),
            (engine.to_vec(), Vec::new()),
            (Vec::new(), families(&["lint"])),
        ];
        assert_eq!(
            config.idle_prebuild_products(&ready),
            ["engine-tests", "headless"]
        );
        assert!(config.idle_prebuild_products(&ready[2..]).is_empty());
        assert_eq!(
            config.lease_prebuild_products(&engine, &[]),
            ["engine-tests"]
        );
    }

    #[test]
    fn shared_root_target_skips_unrelated_leases_and_keeps_forced_and_explicit_checks() {
        let manifest = ignite_core::manifest::Manifest::from_files(&[(
            std::path::PathBuf::from("checks.toml"),
            r#"[product.boundary]
dir = "ui"
build = "cargo check -p ui"
inputs = ["crate-lib:ui"]
outputs = ["target"]
[product.engine-tests]
dir = "engine"
build = "cargo build -p engine"
inputs = ["crate-closure"]
outputs = ["target", "engine/target/debug"]
[product.headless]
dir = "ui"
build = "cargo build -p headless"
inputs = ["crate-lib:headless"]
outputs = ["target", "ui/target/debug"]
[product.python-env]
build = "uv sync"
inputs = ["tools/**"]
outputs = ["tools/.venv"]
[family.boundary]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
zero_extra_builds_only = true
zero_extra_builds_always_when = ["engine/crates/protocol/src/*.rs"]
needs = ["python-env", "boundary"]
list = "list"
run = "run {checks}"
inputs = ["tools/src/ui.py", "engine/crates/protocol/**"]
[family.engine]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["engine-tests"]
list = "list"
run = "run {checks}"
inputs = ["engine/**"]
[family.screens]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["headless"]
list = "list"
run = "run {checks}"
inputs = ["ui/**"]
[family.pytest]
stage = "gate"
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["python-env"]
list = "list"
run = "run {checks}"
inputs = ["tools/**"]"#
                .to_owned(),
        )])
        .unwrap();
        let config = config(&[]);
        config.reload(&manifest);

        let tools = [
            "tools/src/ingest.py".to_owned(),
            "data/catalog.json".to_owned(),
        ];
        assert!(config.lease_prebuild_products(&tools, &[]).is_empty());
        let kernel = ["engine/crates/kernel/src/lib.rs".to_owned()];
        assert_eq!(
            config.lease_prebuild_products(&kernel, &[]),
            ["engine-tests"]
        );
        let protocol_test = ["engine/crates/protocol/tests/timing.rs".to_owned()];
        assert_eq!(
            config.lease_prebuild_products(&protocol_test, &[]),
            ["engine-tests"]
        );
        let protocol_src = ["engine/crates/protocol/src/lib.rs".to_owned()];
        assert_eq!(
            config.lease_prebuild_products(&protocol_src, &[]),
            ["engine-tests", "boundary"]
        );
        let ui = ["ui/crates/hud/src/lib.rs".to_owned()];
        assert_eq!(config.lease_prebuild_products(&ui, &[]), ["headless"]);
        let repair = ["boundary".to_owned()];
        assert_eq!(
            config.lease_prebuild_products(&tools, &repair),
            ["boundary"]
        );
        assert!(
            config
                .idle_prebuild_products(&[(tools.to_vec(), Vec::new())])
                .is_empty()
        );
        assert_eq!(
            config.idle_prebuild_products(&[
                (tools.to_vec(), Vec::new()),
                (protocol_src.to_vec(), Vec::new()),
            ]),
            ["boundary", "engine-tests"]
        );
    }

    #[test]
    fn an_empty_directory_counts_as_missing() {
        let root = ignite_core::test_files::temp_dir()
            .join(format!("ignite-choice-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rust/target/debug")).unwrap();
        fs::create_dir_all(root.join("rust/second/target")).unwrap();
        let wanted = ["rust/target", "rust/second/target", "ui/node_modules"];
        assert_eq!(missing(&root, &wanted), 2);
        let _ = fs::remove_dir_all(&root);
    }
}
