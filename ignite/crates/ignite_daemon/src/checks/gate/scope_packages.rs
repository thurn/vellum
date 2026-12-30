//! Package scoping for gates that build only the packages a change edits (`zero_extra_builds`),
//! and for the replays that follow them.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::CheckName;
use ignite_core::inputs::{self, Area, CrateGraph};
use ignite_core::manifest::{Family, InputPattern, Product};

use super::{Checks, Context, OpenTree, Prepared};
use crate::land::both_sides::Sides;

/// The packages that hold `paths`.
pub(super) fn edited_packages<'a>(
    paths: impl IntoIterator<Item = &'a String>,
    graph: &CrateGraph,
) -> BTreeSet<String> {
    paths
        .into_iter()
        .filter_map(|path| match inputs::area(path, graph) {
            Area::Package(name) => Some(name),
            Area::Directory(_) => None,
        })
        .collect()
}

/// The packages that compile a source file among `paths`: those that hold one
/// ([`edited_packages`]), and those with a target whose root file is in another package's source
/// directory at or above one ([`inputs::Package::target_dirs`]).
///
/// A family with `gate_edited_packages = true` is scoped to these. A library's private unit tests
/// can be a target of a separate package, which lints them with `cfg(test)` set. Scoped to
/// the package that holds the file, the gate never saw those warnings: nine of the eleven lint
/// failures that cloud landings left on the tip from December 26 to 12:55 PM Pacific on
/// December 28, 2026 were in such packages alone. Test families keep to [`edited_packages`],
/// because they would link each of those packages' test programs too.
pub(super) fn compiling_packages(paths: &[String], graph: &CrateGraph) -> BTreeSet<String> {
    let mut packages = edited_packages(paths, graph);
    packages.extend(
        graph
            .packages
            .iter()
            .filter(|p| !p.target_dirs.is_empty() && paths.iter().any(|path| p.contains_path(path)))
            .map(|p| p.name.clone()),
    );
    packages
}

/// The members a gate that builds only edited packages builds for `family`: the edited ones, and
/// each member that matches the family's `scope_dependents` and depends on an edited member,
/// directly or through others. On 2026-12-16 a change to the main menu's library packages
/// built and listed only those two packages, so the menu's tests, in a separate test package
/// that depends on them, were left cold to the tip, and eight of them failed there.
pub(super) fn scoped_packages(
    members: &[&inputs::Package],
    edited: &BTreeSet<String>,
    family: &Family,
    graph: &inputs::CrateGraph,
) -> Vec<String> {
    let touched: BTreeSet<&str> = members
        .iter()
        .filter(|p| edited.contains(&p.name))
        .map(|p| p.name.as_str())
        .collect();
    if touched.is_empty() {
        return Vec::new();
    }
    members
        .iter()
        .filter(|p| {
            let dependent = || {
                inputs::closure(&p.name, graph)
                    .is_ok_and(|closure| closure.iter().any(|dep| touched.contains(dep.as_str())))
            };
            touched.contains(p.name.as_str())
                || (family
                    .scope_dependents
                    .iter()
                    .any(|glob| inputs::path_matches(glob, &p.name))
                    && dependent())
        })
        .map(|p| p.name.clone())
        .collect()
}

fn product_accepts_packages(product: &Product) -> bool {
    product
        .build
        .split_whitespace()
        .any(|word| word == "{packages}")
}

/// The one product `family` needs whose build takes `{packages}`, or `None` when it needs none
/// or several.
fn package_product<'a>(checks: &'a Checks, family: &'a Family) -> Option<(&'a str, &'a Product)> {
    let mut matching = family.needs.iter().filter_map(|need| {
        let declared = checks.settings.manifest.products.get(need)?;
        product_accepts_packages(declared).then_some((need.as_str(), declared))
    });
    matching.next().filter(|_| matching.next().is_none())
}

fn touches_non_crate_inputs(
    checks: &Checks,
    ctx: &Context,
    name: &str,
    family: &Family,
    product: &Product,
    changed: &[String],
) -> bool {
    if checks
        .manifest_file(ctx, name)
        .is_some_and(|file| changed.iter().any(|path| inputs::path_matches(&file, path)))
    {
        return true;
    }
    family
        .inputs
        .iter()
        .chain(&product.inputs)
        .any(|pattern| match pattern {
            InputPattern::Path(glob) => changed.iter().any(|path| inputs::path_matches(glob, path)),
            _ => false,
        })
}

pub(in crate::checks) fn touched_members(
    tree: &OpenTree,
    declared: &Product,
    edited: &BTreeSet<String>,
    family: &Family,
) -> Vec<String> {
    let dir = declared.dir.as_deref().unwrap_or("");
    let members: Vec<_> = tree
        .graph
        .dir_packages(dir)
        .members
        .into_iter()
        .filter(|p| !declared.exclude.contains(&p.name))
        .collect();
    scoped_packages(&members, edited, family, &tree.graph)
}

/// [`touched_members`] for a family whose gate lists tests, less the packages that can list none
/// ([`Family::lists_none_of`]). When none of them can list any, all are kept, so that the caller
/// can tell this from a change that edits no package.
///
/// The gate used to build every edited package that shared a change with one that has tests.
/// Cargo compiles a library named with `-p` even when it has no test target, with everything the
/// library depends on. Of 2,227 commits to one workspace in the four days to December 26, 2026,
/// 444 compiled libraries this way that none of their tests needed.
pub(super) fn listed_members(
    tree: &OpenTree,
    declared: &Product,
    edited: &BTreeSet<String>,
    family: &Family,
) -> Vec<String> {
    let touched = touched_members(tree, declared, edited, family);
    let (none, listed): (Vec<_>, Vec<_>) = touched
        .into_iter()
        .partition(|package| family.lists_none_of(std::slice::from_ref(package), &tree.graph));
    if listed.is_empty() { none } else { listed }
}

pub(super) fn merge_packages(
    packages: &mut BTreeMap<String, Vec<String>>,
    product: String,
    selected: Vec<String>,
) {
    let built = packages.entry(product).or_default();
    for package in selected {
        if !built.contains(&package) {
            built.push(package);
        }
    }
}

pub(super) fn add_scoped_packages(
    scopes: &mut BTreeMap<String, Vec<String>>,
    packages: &mut BTreeMap<String, Vec<String>>,
    name: &str,
    listing: &[String],
    selected: &[String],
) {
    scopes.insert(name.to_owned(), selected.to_vec());
    // Families that share a product each add their packages: one family's `scope_dependents`
    // must not take another's edited packages away.
    for need in listing {
        merge_packages(packages, need.clone(), selected.to_vec());
    }
}

/// For a `nextest` family whose ticket repairs one or more open regressions, returns the packages
/// to scope the gate's listing and build to: the regression checks' packages plus any edited
/// packages that can list tests. Returns `None` when the family cannot be listed by package, a
/// regression check's package is unknown, or the build manager falls back to a whole build.
pub(super) fn scoped_repair_packages(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    name: &str,
    family: &Family,
    edited: &BTreeSet<String>,
    repair_checks: &[&CheckName],
) -> Option<Vec<String>> {
    if !Checks::lists_packages(family) {
        return None;
    }
    let product = family
        .list_needs
        .as_ref()
        .unwrap_or(&family.needs)
        .first()?;
    let declared = checks.settings.manifest.products.get(product)?;
    let mut packages: BTreeSet<String> = checks
        .packages_holding(tree, name, repair_checks)?
        .into_iter()
        .collect();
    let touched = listed_members(tree, declared, edited, family);
    if !family.lists_none_of(&touched, &tree.graph) {
        packages.extend(touched);
    }
    let merged: Vec<String> = packages.into_iter().collect();
    let selected = ctx.builds.selected(&tree.id, product, &merged);
    (!selected.is_empty()).then_some(selected)
}

/// For an `always` family with `gate_edited_packages = true`, finds the single `{packages}`
/// product in `family.needs` and the packages to build and check in the gate: those that compile
/// an edited file ([`compiling_packages`]), plus `scope_dependents`. Returns `None` when the gate must build the whole product instead: when the family
/// has no unique `{packages}` product, when a non-crate input of the family or product changed,
/// when no member package compiles an edited file, or when the build manager falls back to a whole build.
pub(super) fn scoped_always_product(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    name: &str,
    family: &Family,
    changed: &[String],
) -> Option<(String, Vec<String>)> {
    let (product, declared) = package_product(checks, family)?;
    if touches_non_crate_inputs(checks, ctx, name, family, declared, changed) {
        return None;
    }
    let edited = compiling_packages(changed, &tree.graph);
    let touched = touched_members(tree, declared, &edited, family);
    if touched.is_empty() {
        return None;
    }
    let selected = ctx.builds.selected(&tree.id, product, &touched);
    if selected.is_empty() {
        return None;
    }
    Some((product.to_owned(), selected))
}

impl Checks {
    /// Narrows a replay's checks of each `whole` family with `gate_edited_packages = true` to the
    /// packages that compile a file the change edits ([`compiling_packages`]), plus the family's
    /// `scope_dependents`. `prepared`
    /// already holds only the checks whose inputs both sides touch ([`Sides::narrow`]). The checks
    /// in `named` stay.
    ///
    /// Leaving packages that only landed commits edit to tip and train verification matches what
    /// the gate already does via [`scoped_always_product`]. Keeping landed commits' edited
    /// packages pulled high-fan-in downstream packages into the replays of small leaf and library
    /// changes whenever any commit landed since the gated base edited them: in the three hours to
    /// 2:30 PM Pacific on December 25, 2026, 80 replays whose own gate build was scoped rebuilt
    /// every card package (421.3 CPU-minutes, 43% of all lint landing build CPU). Every package
    /// the change edits is still rechecked in the replay whenever a landed commit touches its
    /// inputs.
    ///
    /// A change that edits an input outside the packages keeps every check, as in the gate. Such
    /// an edit among the landed commits does not: the gates of those commits built every package.
    ///
    /// A family that runs only because `[land] recheck_shared_packages` names it keeps the
    /// packages that compile an edited file of each side, and no other whatever else changed.
    pub(crate) fn narrow_replay_packages(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        sides: &Sides,
        prepared: &mut [Prepared],
        named: &[CheckName],
        whole: &[&str],
    ) {
        let land = &ctx.config.land;
        let edited = compiling_packages(&sides.change, &tree.graph);
        let landed = compiling_packages(&sides.landed, &tree.graph);
        for listed in prepared {
            let name = listed.family.as_str();
            if whole.contains(&name)
                && !land.recheck_builds
                && land.recheck_shared_packages.iter().any(|f| f == name)
            {
                listed.keyed.retain(|keyed| {
                    let package = keyed.listed.package.as_ref();
                    named.contains(&keyed.listed.check)
                        || package.is_some_and(|p| edited.contains(p) && landed.contains(p))
                });
                continue;
            }
            if !ctx.config.gate.zero_extra_builds {
                continue;
            }
            let Some(family) = self.settings.manifest.families.get(name).map(|d| &d.family) else {
                continue;
            };
            if !whole.contains(&name) || !family.gate_edited_packages {
                continue;
            }
            let Some((_, declared)) = package_product(self, family) else {
                continue;
            };
            // A lock edit can reach packages outside the source directories
            // edited by the change. Both-side key selection already judged it.
            if sides.change.iter().any(|p| inputs::is_lock(p))
                || touches_non_crate_inputs(self, ctx, name, family, declared, &sides.change)
            {
                continue;
            }
            let kept = touched_members(tree, declared, &edited, family);
            listed.keyed.retain(|keyed| {
                named.contains(&keyed.listed.check)
                    || keyed
                        .listed
                        .package
                        .as_ref()
                        .is_none_or(|package| kept.contains(package))
            });
        }
    }
}
