//! What the producer built and what survived extraction into the checkout.

use std::fmt::{self, Write as _};
use std::fs;
use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::inputs::{self, CrateGraph};
use ignite_core::manifest::InputPattern;
use ignite_core::protocol::hub::CompileUnit;
use ignite_core::time::SystemClock;
use ignite_core::traits::Clock;
use serde::Deserialize;

use super::{Shortfall, record_file, recorded};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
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
    if let (Some(items), Some(short)) = (&mut products, short)
        && let Ok(Some(config)) = crate::manifests::read_config(checkout)
        && let Ok(Some(manifest)) = crate::manifests::in_tree(checkout, &config.repository.checks)
    {
        for item in items {
            if let Some(product) = manifest.products.get(&item.name) {
                item.apply_shortfall(&product.outputs, short);
            }
        }
    }
    products
}

impl Product {
    fn apply_shortfall(&mut self, outputs: &[String], short: &Shortfall) {
        if self.state == "omitted" {
            return;
        }
        let missing: Vec<_> = outputs
            .iter()
            .filter(|path| {
                short
                    .left_out
                    .iter()
                    .any(|(dir, _)| Path::new(path).starts_with(dir))
            })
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
        let _ = write!(
            self.reason,
            "left out {} for lack of disk space",
            missing.join(", ")
        );
    }
}

/// A gate may run in a new process. Keep the built names beside the existing
/// commit record and check the revision before using them. A missing report
/// never prevents a build.
pub(super) fn remember(checkout: &Path, commit: &Commit, products: Option<&[Product]>) {
    let file = record_file(checkout).with_extension("cloud-pack-products");
    let built: Vec<_> = products
        .unwrap_or_default()
        .iter()
        .filter(|p| p.state == "built")
        .map(|p| p.name.as_str())
        .collect();
    if let Ok(data) = serde_json::to_vec(&(commit.as_str(), built)) {
        let _ = fs::write(file, data);
    }
}

pub(crate) fn rebuild_reason(
    checkout: &Path,
    product: &str,
    patterns: &[InputPattern],
    graph: &CrateGraph,
    units: &[CompileUnit],
) -> Option<String> {
    if !units.iter().any(|unit| unit.mode != crate::wrap::RUN_MODE) {
        return None;
    }
    let pack = recorded(checkout)?;
    let data = fs::read(record_file(checkout).with_extension("cloud-pack-products")).ok()?;
    let (revision, built): (String, Vec<String>) = serde_json::from_slice(&data).ok()?;
    if revision != pack.as_str() || !built.iter().any(|name| name == product) {
        return None;
    }
    // Compare tracked inputs only. The compiler wrapper already checked for
    // other hashes of each unit in its output directory.
    if let Ok(paths) = ignite_git::changed::tracked_since(checkout, &pack)
        && let Ok(changed) = inputs::touched(patterns, graph, &paths)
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
