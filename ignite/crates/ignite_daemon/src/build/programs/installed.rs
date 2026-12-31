//! A product held at some inputs has their programs in the tree's output directory, where a
//! tool may run them by path. An earlier snapshot can answer for those inputs, and another
//! command can replace a program, so both are accounted for here.

use std::fs;
use std::io;
use std::path::Path;

use ignite_core::ids::InputHash;

use super::{absent_is_ok, copy};
use crate::build::Request;
use crate::build::store::Change;

/// Replaces the tree's copy of each of `programs` with the one in `snapshot`. As Cargo does, it
/// puts a new file in the old one's place, so a snapshot linked to the old file keeps it.
pub(super) fn install(snapshot: &Path, tree: &Path, programs: &[String]) -> io::Result<()> {
    for program in programs {
        let program = format!("{program}{}", std::env::consts::EXE_SUFFIX);
        let to = tree.join(&program);
        fs::create_dir_all(to.parent().unwrap_or(tree))?;
        absent_is_ok(fs::remove_file(&to))?;
        copy(&snapshot.join(&program), &to, false)?;
    }
    Ok(())
}

impl crate::build::BuildManager {
    /// Stops counting `request` as held, because its outputs no longer match what was built.
    /// `hash` is that of the inputs being built now.
    pub(super) fn forget_held(&self, request: &Request, hash: &InputHash) {
        let mut state = crate::build::lock(&self.state);
        if state.held.remove(request).is_some() {
            self.store_change(request, hash, &Change::NotHeld);
        }
    }
}
