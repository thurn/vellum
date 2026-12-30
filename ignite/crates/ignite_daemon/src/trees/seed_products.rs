//! What the producer built and what survived extraction into the checkout.

use std::fmt::{self, Write as _};
use std::fs;
use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::inputs::{self, CrateGraph};
use ignite_core::manifest::Product as Declared;
use ignite_core::protocol::hub::CompileUnit;
use ignite_core::time::SystemClock;
use ignite_core::traits::Clock;
use serde::{Deserialize, Serialize};

use super::{Shortfall, record_file, recorded};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Product {
    name: String,
    state: String,
    #[serde(default)]
    reason: String,
}

impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.name, self.state)?;
        if !self.reason.is_empty() {
            write!(f, " ({})", self.reason)?;
        }
        Ok(())
    }
}

pub(super) fn age(checkout: &Path, commit: &Commit) -> Option<u64> {
    let at = ignite_git::committed_at(checkout, commit).ok()?;
    Some(SystemClock.now().seconds_since(at) as u64)
}

/// Match declared outputs by path component. Products in the same workspace can
/// write entirely different target directories, or share only some of them.
pub(super) fn restored(
    checkout: &Path,
    mut products: Option<Vec<Product>>,
    short: Option<&Shortfall>,
) -> Option<Vec<Product>> {
    if let (Some(items), Some(short)) = (&mut products, short) {
        let gone: Vec<&str> = short.left_out.iter().map(|(dir, _)| dir.as_str()).collect();
        mark_missing(
            checkout,
            items,
            &gone,
            ("left out", "for lack of disk space"),
        );
    }
    products
}

/// Records that cleanup deleted `dir` after the restore, so that [`rebuild_reason`] can say
/// why a product the pack brought compiles again. A product that already lost all its
/// outputs keeps the first reason.
pub(in crate::trees) fn discarded(checkout: &Path, dir: &str) {
    let file = record_file(checkout).with_extension("cloud-pack-products");
    let Some((revision, mut products)) = fs::read(&file)
        .ok()
        .and_then(|data| serde_json::from_slice::<(String, Vec<Product>)>(&data).ok())
    else {
        return;
    };
    mark_missing(
        checkout,
        &mut products,
        &[dir],
        ("discarded", "to free disk space"),
    );
    if let Ok(data) = serde_json::to_vec(&(revision, products)) {
        let _ = fs::write(file, data);
    }
}

/// Marks each product whose declared outputs lie in a folder of `gone`.
fn mark_missing(checkout: &Path, items: &mut [Product], gone: &[&str], why: (&str, &str)) {
    if let Ok(Some(config)) = crate::manifests::read_config(checkout)
        && let Ok(Some(manifest)) = crate::manifests::in_tree(checkout, &config.repository.checks)
    {
        for item in items {
            if let Some(product) = manifest.products.get(&item.name) {
                item.lose(&product.outputs, gone, why);
            }
        }
    }
}

impl Product {
    fn lose(&mut self, outputs: &[String], gone: &[&str], (how, why): (&str, &str)) {
        if self.state == "omitted" {
            return;
        }
        let missing: Vec<_> = outputs
            .iter()
            .filter(|path| gone.iter().any(|dir| Path::new(path).starts_with(dir)))
            .cloned()
            .collect();
        if missing.is_empty() {
            return;
        }
        if missing.len() == outputs.len() {
            "omitted"
        } else {
            "partial"
        }
        .clone_into(&mut self.state);
        if !self.reason.is_empty() {
            self.reason.push_str(", ");
        }
        let _ = write!(self.reason, "{how} {} {why}", missing.join(", "));
    }
}

/// A gate may run in a new process. Keep each product's state and reason beside the
/// existing commit record and check the revision before using them. A missing report
/// never prevents a build.
pub(super) fn remember(checkout: &Path, commit: &Commit, products: Option<&[Product]>) {
    let file = record_file(checkout).with_extension("cloud-pack-products");
    if let Ok(data) = serde_json::to_vec(&(commit.as_str(), products.unwrap_or_default())) {
        let _ = fs::write(file, data);
    }
}

/// Why the build of `product` for `packages` compiled `units` although a pack was unpacked:
/// the pack left the product out, an input of the packages built changed since, or a crate's
/// build hash differs.
pub(crate) fn rebuild_reason(
    checkout: &Path,
    product: &str,
    declared: &Declared,
    packages: &[String],
    graph: &CrateGraph,
    units: &[CompileUnit],
) -> Option<String> {
    if !units.iter().any(|unit| unit.mode != crate::wrap::RUN_MODE) {
        return None;
    }
    let pack = recorded(checkout)?;
    let data = fs::read(record_file(checkout).with_extension("cloud-pack-products")).ok()?;
    let (revision, products): (String, Vec<Product>) = serde_json::from_slice(&data).ok()?;
    if revision != pack.as_str() {
        return None;
    }
    let packed = products.iter().find(|item| item.name == product)?;
    if packed.state != "built" {
        return Some(format!("pack {pack} has {packed}"));
    }
    // Compare tracked inputs only. The compiler wrapper already checked for
    // other hashes of each unit in its output directory.
    if let Ok(patterns) = crate::build::built_inputs(declared, packages, units, graph)
        && let Ok(paths) = ignite_git::changed::tracked_since(checkout, &pack)
        && let Ok(changed) = inputs::touched(&patterns, graph, &paths)
        && let Some(path) = changed.first()
    {
        return Some(format!("input {path} changed since pack {pack}"));
    }
    let unit = units.iter().find(|unit| unit.hash_changed == Some(true))?;
    Some(format!(
        "{} has a different build hash from an existing output",
        unit.crate_name
    ))
}
