//! Gate triggers on the manifest of an open tree.

use super::{Adapter, Family};

pub(super) fn validate(family: &Family) -> Result<(), (String, String)> {
    if !family.gate_skip_under.is_empty()
        && (family.adapter != Adapter::Jsonl
            || family.gate_skip_under.iter().any(|dir| {
                !crate::protocol::delegation::is_relative_file(dir)
                    || dir.contains(['*', '?', '[', ']'])
            }))
    {
        return Err((
            "gate_skip_under".to_owned(),
            "requires a jsonl adapter and literal relative parent directories".to_owned(),
        ));
    }
    if !family.rule_inputs.is_empty() && family.adapter != Adapter::Jsonl {
        return Err((
            "rule_inputs".to_owned(),
            "requires adapter = \"jsonl\", whose list lines name the rule sample".to_owned(),
        ));
    }
    if family.gate_inputs_run_on_replay && family.gate_inputs.is_empty() {
        return Err((
            "gate_inputs_run_on_replay".to_owned(),
            "requires gate_inputs, which names the checks and the paths".to_owned(),
        ));
    }
    if family.gate_inputs_direct_nextest
        && (family.adapter != Adapter::Nextest
            || family.gate_inputs.is_empty()
            || family.direct_nextest().is_none()
            || family.needs.is_empty()
            || family.list_needs.as_ref().and_then(|p| p.first()) != family.needs.first())
    {
        return Err((
            "gate_inputs_direct_nextest".to_owned(),
            "requires nextest, gate_inputs, a cargo nextest run command and the same first product in needs and list_needs".to_owned(),
        ));
    }
    if family.gate_edited_packages && !family.always {
        return Err((
            "gate_edited_packages".to_owned(),
            "requires always = true".to_owned(),
        ));
    }
    if family.digest_changes_run_in_gate {
        if family.adapter != Adapter::Jsonl {
            return Err((
                "digest_changes_run_in_gate".to_owned(),
                "requires adapter = \"jsonl\"".to_owned(),
            ));
        }
        if family.digest_inputs.is_empty() {
            return Err((
                "digest_changes_run_in_gate".to_owned(),
                "requires digest_inputs to name the files that determine check digests".to_owned(),
            ));
        }
    }
    if !family.digest_gate_inputs.is_empty() && !family.digest_changes_run_in_gate {
        return Err((
            "digest_gate_inputs".to_owned(),
            "requires digest_changes_run_in_gate = true".to_owned(),
        ));
    }
    for (check, paths) in &family.digest_gate_inputs {
        if check.is_empty() || paths.is_empty() {
            return Err((
                "digest_gate_inputs".to_owned(),
                "requires a check glob and at least one path".to_owned(),
            ));
        }
    }
    Ok(())
}

impl Family {
    /// Whether a landing gate may consider this family for a change to `changed`. A family
    /// whose `platforms` is `{ any_of = [...] }` is considered only when the change touches
    /// one of its `dispatch_paths` (never, when it has none): its inputs alone would make a
    /// gate on every listed system run it, such as a cross-build for another system on a Mac
    /// for every change to the client. Every other family is always considered, and the gate
    /// then decides from its inputs.
    pub fn gate_admits(&self, changed: &[String]) -> bool {
        !self.platforms.gated_by_dispatch_paths()
            || self.dispatch_paths.as_ref().is_some_and(|patterns| {
                changed.iter().any(|path| {
                    patterns
                        .iter()
                        .any(|pattern| crate::inputs::path_matches(pattern, path))
                })
            })
    }

    /// Whether the family is in the always set for a change to `changed`: `always`, narrowed by
    /// `always_when` when that names any paths, and by `always_unless`.
    pub fn always_for(&self, changed: &[String]) -> bool {
        let touches = |patterns: &[String]| {
            changed.iter().any(|path| {
                patterns
                    .iter()
                    .any(|pattern| crate::inputs::path_matches(pattern, path))
            })
        };
        self.always
            && (self.always_when.is_empty() || touches(&self.always_when))
            && !touches(&self.always_unless)
    }

    /// Whether the change to `changed` edits a file this family's checks come from
    /// (`gate_list_paths`) in a family whose checks run in the gate when their own inputs change
    /// (`own_inputs_run_in_gate`). The gate then builds what the family's listing and checks
    /// need, as for the always set, instead of leaving the family to the tip when those products
    /// are not current: a hand-written oracle scenario added to a card file was never listed by
    /// its landing, because editing the card made the scenario dump binary stale, and it first
    /// played, and failed, at the tip.
    pub fn lists_edited_own_inputs(&self, changed: &[String]) -> bool {
        self.own_inputs_run_in_gate
            && changed.iter().any(|path| {
                self.gate_list_paths
                    .iter()
                    .any(|pattern| crate::inputs::path_matches(pattern, path))
            })
    }

    /// Whether `path` holds rules this family's checks judge by (`rule_inputs`).
    pub fn holds_rules(&self, path: &str) -> bool {
        self.rule_inputs
            .iter()
            .any(|pattern| crate::inputs::path_matches(pattern, path))
    }

    /// The check-name prefixes in `gate_inputs` whose paths `changed` touches: a check whose
    /// name starts with one of them runs in the gate. The gate finds these once per family and
    /// then tests each check's name against them, rather than matching the changed paths again
    /// for every check.
    pub fn touched_gate_inputs(&self, changed: &[String]) -> Vec<&str> {
        self.gate_inputs
            .iter()
            .filter(|(_, patterns)| {
                changed.iter().any(|path| {
                    patterns
                        .iter()
                        .any(|pattern| crate::inputs::path_matches(pattern, path))
                })
            })
            .map(|(prefix, _)| prefix.as_str())
            .collect()
    }

    /// The check-name prefixes whose checks a replay of a change to `changed` runs again:
    /// those of [`Family::touched_gate_inputs`] with `gate_inputs_run_on_replay`, else none.
    pub fn replayed_gate_inputs(&self, changed: &[String]) -> Vec<&str> {
        if self.gate_inputs_run_on_replay {
            self.touched_gate_inputs(changed)
        } else {
            Vec::new()
        }
    }

    /// Whether `changed` forces checks of this family that need the products its other checks
    /// need, so that the gate builds them as for the always set: those from an edited file
    /// ([`Family::lists_edited_own_inputs`]) and those `gate_inputs` names, unless they run
    /// without those products (`gate_inputs_direct_nextest`).
    pub fn forces_builds(&self, changed: &[String]) -> bool {
        self.lists_edited_own_inputs(changed)
            || (!self.gate_inputs_direct_nextest && !self.touched_gate_inputs(changed).is_empty())
    }

    /// Keep the exact test profile, package selection and flags of the normal command.
    /// Only the wrapper that prepares extra runtime data is optional.
    pub fn direct_nextest(&self) -> Option<&str> {
        let run = self.run.as_deref()?;
        let start = run.find("cargo nextest run ")?;
        (start == 0 || run.as_bytes()[start - 1].is_ascii_whitespace()).then_some(&run[start..])
    }

    /// Apply the current policy to a fresh copy of a tree's declarations.
    /// The daemon keeps the original triggers for the next policy reload.
    pub fn apply_gate_policy(&mut self, zero_extra_builds: bool) {
        if !zero_extra_builds && let Some(paths) = &self.legacy_always_when {
            self.always = true;
            self.always_when.clone_from(paths);
        }
        if zero_extra_builds && let Some(paths) = &self.zero_extra_builds_always_when {
            self.always = !paths.is_empty();
            self.always_when.clone_from(paths);
        }
    }
}

impl super::Manifest {
    /// Select the active checks on a fresh copy. A dormant replacement cannot
    /// supply coverage for a check that still has to run under the old policy.
    pub fn apply_gate_policy(&mut self, enabled: bool) {
        self.families.retain(|_, declared| {
            declared.family.apply_gate_policy(enabled);
            enabled || !declared.family.zero_extra_builds_only
        });
        self.covered_by.retain(|name, other| {
            self.families.contains_key(name) && self.families.contains_key(other)
        });
    }
}
