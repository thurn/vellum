//! Source validation for kept listings and enforcement of declared `check_inputs`.
//!
//! A listing records the hash of its sources: what its checks' own inputs name, and—when the
//! family does not declare a closed `check_inputs` set—the directory holding each tracked file
//! among them, so a new file beside a check's file also invalidates the listing. When
//! `check_inputs` is declared, [`refuse_undeclared_inputs`] rejects any check that prints a path
//! outside `check_inputs`, so files are hashed directly without widening to unrelated siblings
//! in the same directory. A family that says `list_inputs_complete` has no sources, since its
//! listing hash already covers everything that decides its listing.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use ignite_core::hash::{self, HashParts};
use ignite_core::ids::{InputHash, Oid};
use ignite_core::inputs;
use ignite_core::manifest::{Family, InputPattern};

use super::{Checks, Listed, OpenTree};
use crate::server::Context;

impl Checks {
    /// The patterns that a listing's sources hash covers: each check's own inputs, and—when the
    /// family does not declare a closed `check_inputs` set—the directory holding each tracked
    /// file among them.
    pub(crate) fn source_patterns(
        tree: &OpenTree,
        family: &Family,
        checks: &[Arc<Listed>],
    ) -> Vec<InputPattern> {
        let tracked: HashSet<&str> = tree.tracked.iter().map(String::as_str).collect();
        let widen_files = family.check_inputs.is_empty();
        let mut patterns = BTreeSet::new();
        // Thousands of checks name the same few hundred paths.
        let named: HashSet<&String> = checks.iter().flat_map(|c| c.inputs.iter()).collect();
        for text in named {
            if widen_files
                && tracked.contains(text.as_str())
                && let Some((dir, _)) = text.rsplit_once('/')
            {
                patterns.insert(dir.to_owned());
            }
            patterns.insert(text.clone());
        }
        patterns.into_iter().map(InputPattern::from).collect()
    }

    /// The sources of a listing in the tree: none when `list_inputs` alone decides it, since
    /// its listing hash then covers it.
    pub(crate) fn listed_source_paths(
        ctx: &Context,
        tree: &OpenTree,
        graph: &inputs::CrateGraph,
        family: &Family,
        checks: &[Arc<Listed>],
    ) -> Vec<String> {
        if ctx.config.gate.zero_extra_builds && family.list_inputs_complete {
            return Vec::new();
        }
        Self::source_paths(tree, graph, family, checks)
    }

    /// The paths of a listing's sources in the tree. A pattern that names nothing now names no
    /// path, so a file that is gone changes the hash.
    pub(crate) fn source_paths(
        tree: &OpenTree,
        graph: &inputs::CrateGraph,
        family: &Family,
        checks: &[Arc<Listed>],
    ) -> Vec<String> {
        let mut paths = BTreeSet::new();
        for pattern in Self::source_patterns(tree, family, checks) {
            let one = std::slice::from_ref(&pattern);
            if let Ok(found) = inputs::resolve(one, None, graph, &tree.tracked) {
                paths.extend(found);
            }
        }
        paths.into_iter().collect()
    }

    /// The hash of a listing's sources from their object IDs, sorted by path.
    pub(crate) fn sources_hash(ids: &[(String, Oid)]) -> InputHash {
        hash::input_hash(&HashParts {
            inputs: ids,
            digest: None,
            commands: &[],
            toolchain: "",
            platform: None,
        })
    }
}

/// Refuses each check that prints an input of its own that the family's `check_inputs` does not
/// name, when it names any. A gate without a kept listing judges such a family by those inputs
/// alone, so a check reading another file could be left out of a change to it.
pub(super) fn refuse_undeclared_inputs(listed: &mut [Listed], family: &Family) {
    if family.check_inputs.is_empty() {
        return;
    }
    for check in listed.iter_mut().filter(|c| c.refused.is_none()) {
        let undeclared: Vec<&str> = check
            .inputs
            .iter()
            .filter(|input| !family.check_inputs.contains(input))
            .map(String::as_str)
            .collect();
        if !undeclared.is_empty() {
            check.refused = Some(format!(
                "{} prints inputs its family's check_inputs does not name: {}",
                check.check,
                undeclared.join(", ")
            ));
        }
    }
}
