//! Commits that change a check's result key although they touch none of the paths it hashed.
//!
//! A landing keeps a check's pass between its passes while `staging` changes none of the paths
//! that the check's key hashed (see `crate::land::turn`). Those paths do not say everything the
//! key depends on. The key also hashes the family's commands, which its manifest holds, and the
//! check's digest, which stands for the files that `digest_inputs` names. And a new file that a
//! glob of the family names was not there to be hashed.

use ignite_core::hash;
use ignite_core::ids::CheckName;
use ignite_core::inputs::{is_within, path_matches};
use ignite_core::manifest::InputPattern;

use super::{Checks, run_reads};
use crate::server::Context;

/// Whether one of `landed` is a path that the glob `pattern` names. A path without a wildcard is
/// hashed under its own name, so its edits show there.
fn glob_names(pattern: &InputPattern, landed: &[String]) -> bool {
    matches!(pattern, InputPattern::Path(glob) if glob.contains(['*', '?'])
        && landed.iter().any(|path| path_matches(glob, path)))
}

impl Checks {
    /// Whether the edits of `landed` may give `check` another result key without touching a path
    /// that its last key hashed. A baseline comparison also needs to rule out changes to
    /// how the baseline listing or crate inputs were resolved.
    pub(crate) fn may_rekey(
        &self,
        ctx: &Context,
        check: &CheckName,
        landed: &[String],
        comparison: bool,
    ) -> bool {
        let declared_in = self.command_files(ctx, check.family());
        if landed
            .iter()
            .any(|path| declared_in.iter().any(|file| is_within(path, file)))
        {
            return true;
        }
        let manifest = &self.settings.manifest;
        let Some(declared) = manifest.families.get(check.family()) else {
            return true;
        };
        let family = &declared.family;
        // The crates of a digest are known only from a tree's crate graph.
        let digested = family.digest_inputs.iter().any(|pattern| match pattern {
            InputPattern::Path(path) => landed.iter().any(|edited| path_matches(path, edited)),
            _ => !landed.is_empty(),
        });
        // A nextest check is named after its binary, whose name starts with its package. Its key
        // hashes what its build was seen to read instead of the products' path patterns.
        let recorded = run_reads::records(family);
        let own = check.as_str().split_once(':').map_or("", |(_, name)| name);
        let package = own.split("::").next().filter(|_| recorded);
        let products = if recorded {
            Vec::new()
        } else {
            hash::product_patterns(family, manifest)
        };
        let mut inputs = family
            .inputs
            .iter()
            .chain(family.package_patterns(package))
            .chain(&products);
        if digested || inputs.clone().any(|pattern| glob_names(pattern, landed)) {
            return true;
        }
        if !comparison {
            return false;
        }
        let listing_changed = family
            .list_inputs
            .iter()
            .any(|pattern| landed.iter().any(|path| path_matches(pattern, path)));
        let mut listing_products = family
            .list_needs
            .iter()
            .flatten()
            .filter_map(|name| manifest.products.get(name))
            .flat_map(|product| &product.inputs);
        // A new manifest, lockfile, build script or Cargo configuration may enter a crate
        // input's resolved paths even though the last key did not hash it.
        let cargo = (recorded || inputs.any(|p| !matches!(p, InputPattern::Path(_))))
            && landed.iter().any(|path| {
                let name = path.rsplit('/').next().unwrap_or(path);
                matches!(
                    name,
                    "Cargo.toml"
                        | "Cargo.lock"
                        | "build.rs"
                        | "rust-toolchain"
                        | "rust-toolchain.toml"
                ) || path.split('/').any(|part| part == ".cargo")
            });
        cargo
            || listing_changed
            || listing_products.any(|input| match input {
                InputPattern::Path(pattern) => {
                    landed.iter().any(|path| path_matches(pattern, path))
                }
                _ => !landed.is_empty(),
            })
    }
}
