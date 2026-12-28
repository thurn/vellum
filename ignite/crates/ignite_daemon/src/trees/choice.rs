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
    /// Outputs to keep on reset and products to prebuild, from `manifest`.
    pub(super) fn products(manifest: &Manifest) -> Products {
        let keep: BTreeSet<String> = manifest
            .products
            .values()
            .flat_map(|product| product.outputs.iter())
            .chain(manifest.adapter_outputs())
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
                                | InputPattern::CrateBuild(_)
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
    /// when `own_inputs_run_in_gate` is set. Families marked `zero_extra_builds_only` are
    /// skipped because they run only in the landing gate and are never reused during a lease.
    pub(super) fn prebuild_triggers(
        manifest: &Manifest,
        prebuild: &[String],
    ) -> BTreeMap<String, Vec<String>> {
        let prebuild_set: BTreeSet<&str> = prebuild.iter().map(String::as_str).collect();
        let mut triggers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for declared in manifest.families.values() {
            let family = &declared.family;
            if family.stage != Stage::Gate || family.zero_extra_builds_only {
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

    /// Prebuild products whose build command uses `{packages}`. Speculative prebuilds pass no
    /// package list and would compile the whole workspace, whereas sessions and zero-extra-builds
    /// gates build only the edited packages, so file-based lease and idle prebuilds skip them.
    pub(super) fn prebuild_package_scoped(
        manifest: &Manifest,
        prebuild: &[String],
    ) -> BTreeSet<String> {
        prebuild
            .iter()
            .filter(|name| {
                manifest
                    .products
                    .get(*name)
                    .is_some_and(|product| product.build.contains("{packages}"))
            })
            .cloned()
            .collect()
    }

    pub(super) fn compiled_outputs(manifest: &Manifest) -> BTreeSet<String> {
        manifest
            .products
            .values()
            .filter(|product| product.uses_build_slot())
            .flat_map(|product| product.outputs.iter())
            .chain(manifest.adapter_outputs())
            .cloned()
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
        self.prebuild_package_scoped
            .set(Self::prebuild_package_scoped(manifest, &prebuild));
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
        let package_scoped = self.prebuild_package_scoped.get();
        let mut selected: Vec<String> = self
            .prebuild
            .get()
            .iter()
            .filter(|product| {
                ranks.get(*product).copied().unwrap_or(3) <= 1 && !package_scoped.contains(*product)
            })
            .cloned()
            .collect();
        selected.sort_by_key(|product| ranks.get(product).copied().unwrap_or(3));
        selected
    }

    /// The product the idle prebuild of a free tree builds: at most one non-package-scoped
    /// product that [`TreeConfig::lease_prebuild_products`] would prebuild for the `ready`
    /// tickets, picking the product needed by the most ready tickets (breaking ties by earliest
    /// ready ticket, then [`TreeConfig::prebuild_order`]). With no ready ticket that needs a
    /// product, nothing.
    ///
    /// A single free tree is leased to one next ticket, so building the union of every ready
    /// ticket's products wastes work across unrelated workspaces and leaves the tree more likely
    /// to be cleaned, re-seeded, or overwritten as staging moves before any lease uses it.
    pub fn idle_prebuild_products(&self, ready: &[(Vec<String>, Vec<String>)]) -> Vec<String> {
        let package_scoped = self.prebuild_package_scoped.get();
        let mut demand: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for (ticket_index, (files, families)) in ready.iter().enumerate() {
            let mut seen = BTreeSet::new();
            for product in self.lease_prebuild_products(files, families) {
                if package_scoped.contains(&product) || !seen.insert(product.clone()) {
                    continue;
                }
                demand
                    .entry(product)
                    .and_modify(|(count, _)| *count += 1)
                    .or_insert((1, ticket_index));
            }
        }
        let order = self.prebuild_order(&[]);
        order
            .into_iter()
            .enumerate()
            .filter_map(|(pos, product)| {
                let &(count, first_ticket) = demand.get(&product)?;
                Some((product, count, first_ticket, pos))
            })
            .max_by(|a, b| {
                a.1.cmp(&b.1)
                    .then_with(|| b.2.cmp(&a.2))
                    .then_with(|| b.3.cmp(&a.3))
            })
            .map_or_default(|(product, ..)| vec![product])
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
#[path = "choice_tests.rs"]
mod tests;
