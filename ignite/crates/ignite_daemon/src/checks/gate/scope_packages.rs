//! Package scoping for gates that build only the packages a change edits (`zero_extra_builds`).

use std::collections::BTreeSet;

use ignite_core::inputs;
use ignite_core::manifest::{Family, InputPattern, Product};

use super::{Checks, Context, OpenTree};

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
            InputPattern::Path(glob) => changed
                .iter()
                .any(|path| inputs::path_matches(glob, path)),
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
    let mut matching = family.needs.iter().filter_map(|need| {
        let declared = checks.settings.manifest.products.get(need)?;
        product_accepts_packages(declared).then_some((need, declared))
    });
    let (product, declared) = matching.next()?;
    if matching.next().is_some() {
        return None;
    }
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
    Some((product.clone(), selected))
}
