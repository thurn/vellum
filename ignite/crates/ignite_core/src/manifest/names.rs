//! Listing a family's checks by name alone, when their digests would decide nothing.

use super::{Adapter, Family};

impl Family {
    /// This family with `list_names` as its `list`, or `None` when it declares none.
    ///
    /// A digest says which checks an edit to the family's `digest_inputs` can change, so that
    /// the others keep their results. When a change also edits something that every check hashes,
    /// no check keeps its result, whatever its digest says. A check listed without a digest
    /// hashes the `digest_inputs` its products read, whole, so it still never keeps a result
    /// that one of them could have changed.
    pub fn listing_names(&self) -> Option<Family> {
        let names = self.list_names.clone()?;
        Some(Family {
            list: Some(names),
            // The names come from the checkout alone, which one core reads.
            list_cores: None,
            ..self.clone()
        })
    }

    /// Whether this is a family as [`Family::listing_names`] gives it.
    pub fn lists_names_alone(&self) -> bool {
        self.list_names.is_some() && self.list == self.list_names
    }
}

/// Refuses `list_names`, with the field and the reason, in a family where a listing without
/// digests or without the checks' other inputs could change which checks the gate runs.
pub(super) fn check(family: &Family) -> Result<(), (&'static str, &'static str)> {
    if family.list_names.is_none() {
        return Ok(());
    }
    if family.adapter != Adapter::Jsonl || family.machine_relative || family.stage_history {
        return Err((
            "list_names",
            "requires a portable JSONL listing that is the same in every stage",
        ));
    }
    if family.digest_inputs.is_empty() {
        return Err(("list_names", "requires digest_inputs"));
    }
    if family.digest_changes_run_in_gate
        || family.own_inputs_run_in_gate
        || !family.gate_list_paths.is_empty()
        || !family.rule_inputs.is_empty()
    {
        return Err((
            "list_names",
            "leaves out what digest_changes_run_in_gate, own_inputs_run_in_gate, \
             gate_list_paths and rule_inputs read from a listing",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::manifest::Manifest;

    #[test]
    fn list_names_needs_digests_that_choose_nothing_in_the_gate() {
        let load = |more: &str| {
            let text = format!(
                "[family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
                 inputs = [\"src/**\"]\nlist = \"list\"\nrun = \"run {{checks}}\"\n\
                 list_cores = 4\nlist_names = \"names\"\n{more}"
            );
            Manifest::from_files(&[("checks/unit.toml".into(), text)])
        };
        let digested = "digest_inputs = [\"cards/**\"]\n";
        let manifest = load(digested).unwrap();
        let family = &manifest.families["unit"].family;
        assert!(!family.lists_names_alone());
        let names = family.listing_names().unwrap();
        assert!(names.lists_names_alone());
        assert_eq!(
            (names.list.as_deref(), names.list_cores),
            (Some("names"), None)
        );
        assert_eq!(load("").unwrap_err().key, "family.unit.list_names");
        for forcing in [
            "digest_changes_run_in_gate = true",
            "own_inputs_run_in_gate = true",
            "gate_list_paths = [\"cards/*.rs\"]",
        ] {
            let refused = load(&format!("{digested}{forcing}\n")).unwrap_err();
            assert_eq!(refused.key, "family.unit.list_names", "{forcing}");
        }
    }
}
