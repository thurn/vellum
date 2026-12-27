//! Which directories a gate seed can copy without touching existing builds.

use std::fs;
use std::path::Path;

use crate::build::outputs_overlap;

use super::portable;

pub(super) fn overlaps(outputs: &[String], dir: &str) -> bool {
    outputs.iter().any(|output| outputs_overlap(output, dir))
}

pub(super) fn missing(root: &Path, dir: &str) -> bool {
    fs::symlink_metadata(root.join(dir))
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
}

/// Backdating a file to match the donor could make an existing build appear current.
/// Skip a partial seed unless the copied and retained targets belong to separate
/// known workspaces with no declared path dependencies outside their roots.
pub(super) fn can_retime(root: &Path, copied: &[String], retained: &[String]) -> bool {
    if retained.is_empty() {
        return true;
    }
    let prefixes = portable::workspace_prefixes(root, copied)
        .zip(portable::workspace_prefixes(root, retained));
    prefixes.is_some_and(|(copied_prefixes, retained_prefixes)| {
        !retained_prefixes
            .iter()
            .any(|prefix| overlaps(&copied_prefixes, prefix.trim_end_matches('/')))
            && copied
                .iter()
                .chain(retained)
                .all(|dir| !portable::has_external_path_deps(root, dir))
    })
}
