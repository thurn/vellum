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
    /// that its last key hashed. A family that no manifest declares may be any other.
    pub(crate) fn may_rekey(&self, ctx: &Context, check: &CheckName, landed: &[String]) -> bool {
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
        digested
            || family
                .inputs
                .iter()
                .chain(family.package_patterns(package))
                .chain(&products)
                .any(|pattern| glob_names(pattern, landed))
    }
}
