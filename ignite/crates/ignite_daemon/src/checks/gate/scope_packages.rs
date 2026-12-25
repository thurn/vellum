//! Package scoping for gates that build only the packages a change edits (`zero_extra_builds`),
//! and for the replays that follow them.

use std::collections::BTreeSet;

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
            InputPattern::Crate(_) | InputPattern::CrateLib(_) | InputPattern::CrateClosure => {
                false
            }
        })
}

pub(super) fn touched_members(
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

/// For an `always` family with `gate_edited_packages = true`, finds the single `{packages}`
/// product in `family.needs` and the edited (plus `scope_dependents`) packages to build and check
/// in the gate. Returns `None` when the gate must build the whole product instead: when the family
/// has no unique `{packages}` product, when a non-crate input of the family or product changed,
/// when no member package was edited, or when the build manager falls back to a whole build.
pub(super) fn scoped_always_product(
    checks: &Checks,
    ctx: &Context,
    tree: &OpenTree,
    name: &str,
    family: &Family,
    edited: &BTreeSet<String>,
    changed: &[String],
) -> Option<(String, Vec<String>)> {
    let (product, declared) = package_product(checks, family)?;
    if touches_non_crate_inputs(checks, ctx, name, family, declared, changed) {
        return None;
    }
    let touched = touched_members(tree, declared, edited, family);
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
    /// packages that the change or the commits landed since its gated base edit, plus the
    /// family's `scope_dependents`. `prepared` already holds only the checks whose inputs both
    /// sides touch ([`Sides::narrow`]). The checks in `named` stay.
    ///
    /// Two changes that each compile alone fail together in a package that one of them edits:
    /// one side renames a function, and the other adds a call with the old name. So the packages
    /// of both sides stay. A package neither side edits, but whose dependencies both sides edit,
    /// is left to tip and train verification, as the gate leaves it. On December 25, 2026,
    /// nearly every change and every few landed commits edited the one library that all the card
    /// packages depend on. Each replay therefore built the whole workspace, though the gate
    /// before it had built only the edited packages, and replays spent 60% of the family's
    /// landing CPU.
    ///
    /// A change that edits an input outside the packages keeps every check, as in the gate. Such
    /// an edit among the landed commits does not: the gates of those commits built every package.
    pub(crate) fn narrow_replay_packages(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        sides: &Sides,
        prepared: &mut [Prepared],
        named: &[CheckName],
        whole: &[&str],
    ) {
        if !ctx.config.gate.zero_extra_builds {
            return;
        }
        let edited = edited_packages(sides.change.iter().chain(&sides.landed), &tree.graph);
        for listed in prepared {
            let name = listed.family.as_str();
            let Some(family) = self.settings.manifest.families.get(name).map(|d| &d.family) else {
                continue;
            };
            if !whole.contains(&name) || !family.gate_edited_packages {
                continue;
            }
            let Some((_, declared)) = package_product(self, family) else {
                continue;
            };
            if touches_non_crate_inputs(self, ctx, name, family, declared, &sides.change) {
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
