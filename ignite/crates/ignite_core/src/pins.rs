//! The machine and provider labels that constrain where a ticket can run, and the tier and
//! effort labels that choose the model it runs on. Each kind is inherited separately: a ticket
//! takes it from its own labels or else from its nearest ancestor that has one.
//! Provider exclusions accumulate instead, so a child cannot override an excluded provider.

use serde::{Deserialize, Serialize};

/// One provider's routing rules. A mixed file list often includes references for a
/// different task. A saved change is direct evidence that the ticket edits a file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProviderExclusion {
    pub labels: Vec<String>,
    pub text: Vec<String>,
    pub paths: Vec<String>,
}

impl ProviderExclusion {
    pub fn matches(
        &self,
        labels: &[String],
        text: &str,
        files: &[String],
        saved: &[String],
    ) -> bool {
        let excluded = |path: &String| {
            self.paths
                .iter()
                .any(|pattern| crate::inputs::path_matches(pattern, path))
        };
        labels.iter().any(|label| self.labels.contains(label))
            || self
                .text
                .iter()
                .any(|needle| !needle.is_empty() && text.contains(needle))
            || saved.iter().any(excluded)
            || (!files.is_empty() && files.iter().all(excluded))
    }
}

/// Ticket metadata listing the providers that refused the ticket's current text.
pub const CONTENT_REFUSALS: &str = "content_refusals";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pins {
    pub machine: Option<String>,
    pub provider: Option<String>,
    /// Explicit exclusions accumulate across the ticket and its ancestors.
    pub excluded: Vec<String>,
    /// The providers in `excluded` because they are reserved for a label that the ticket
    /// neither has nor inherits, each with that label.
    pub reserved: Vec<(String, String)>,
    /// A refusal applies only to this ticket. Children do not inherit it.
    pub refused: Vec<String>,
    /// Cloud accounts whose container refused the ticket's calibration more than once and is
    /// not retried yet. They exclude nothing until [`Pins::refuse_cooling`], because a fleet
    /// machine's worker can use the same provider and a manual launch ignores the cooldown.
    pub cooling: Vec<String>,
}

impl Pins {
    /// Refuses the cooling cloud accounts, for a ticket that automatic cloud dispatch considers.
    pub fn refuse_cooling(&mut self) {
        self.refused.append(&mut self.cooling);
    }

    pub fn admits_machine(&self, machine: &str) -> bool {
        self.machine
            .as_deref()
            .is_none_or(|pin| pin.eq_ignore_ascii_case(machine))
    }

    pub fn refused_by(&self, provider: &str) -> bool {
        self.refused
            .iter()
            .any(|name| name.eq_ignore_ascii_case(provider))
    }

    pub fn excludes_provider(&self, provider: &str) -> bool {
        self.excluded
            .iter()
            .any(|name| name.eq_ignore_ascii_case(provider))
    }

    /// The label `provider` is reserved for, when that is why the ticket excludes it.
    pub fn reservation(&self, provider: &str) -> Option<&str> {
        self.reserved
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(provider))
            .map(|(_, label)| label.as_str())
    }

    pub fn admits_provider(&self, provider: &str) -> bool {
        !self.excludes_provider(provider)
            && !self.refused_by(provider)
            && self
                .provider
                .as_deref()
                .is_none_or(|pin| pin.eq_ignore_ascii_case(provider))
    }

    /// Whether the ticket is pinned to `provider` itself, not merely admitted by having no pin.
    pub fn pinned_to_provider(&self, provider: &str) -> bool {
        self.provider
            .as_deref()
            .is_some_and(|pin| pin.eq_ignore_ascii_case(provider))
    }
}

/// A ticket's `tier:` and `effort:` labels, which choose the model a worker runs it on and the
/// reasoning effort it uses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelLabels {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

impl ModelLabels {
    pub fn is_empty(&self) -> bool {
        self.tier.is_none() && self.effort.is_none()
    }

    /// Reads the first nonempty label of each kind, in the ticket's label order.
    pub fn from_labels(labels: &[String]) -> Self {
        Self {
            tier: first_value(labels, "tier:"),
            effort: first_value(labels, "effort:"),
        }
    }

    /// Adds a `tier:` or `effort:` label to `labels` for each kind that `labels` lacks and
    /// `self` has, so that code reading a ticket's labels sees the inherited values.
    pub fn add_missing_to(&self, labels: &mut Vec<String>) {
        for (prefix, value) in [("tier:", &self.tier), ("effort:", &self.effort)] {
            if let Some(value) = value
                && first_value(labels, prefix).is_none()
            {
                labels.push(format!("{prefix}{value}"));
            }
        }
    }
}

fn first_value(labels: &[String], prefix: &str) -> Option<String> {
    labels
        .iter()
        .filter_map(|label| label.strip_prefix(prefix))
        .find(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The label for a particular machine, using case-insensitive hostnames.
pub fn machine_label(name: &str) -> String {
    format!("machine:{}", name.to_ascii_lowercase())
}

/// Reads the first nonempty pin of each kind and all provider exclusions.
pub fn from_labels(labels: &[String]) -> Pins {
    Pins {
        machine: first_value(labels, "machine:"),
        provider: first_value(labels, "provider:"),
        excluded: labels
            .iter()
            .filter_map(|label| label.strip_prefix("no-provider:"))
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect(),
        ..Pins::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machine_and_provider_pins_are_independent() {
        let labels = [
            "needs:person",
            "provider:",
            "provider:codex",
            "machine:host",
            "machine:other",
        ]
        .map(str::to_owned);
        assert_eq!(
            from_labels(&labels),
            Pins {
                machine: Some("host".to_owned()),
                provider: Some("codex".to_owned()),
                ..Pins::default()
            }
        );
        assert_eq!(from_labels(&["tier:opus".to_owned()]), Pins::default());
    }

    #[test]
    fn provider_exclusions_match_saved_changes_even_with_mixed_references() {
        let rule = ProviderExclusion {
            paths: vec!["special/**".into()],
            ..ProviderExclusion::default()
        };
        let files = ["special/a.rs".to_owned(), "other/b.rs".to_owned()];
        assert!(!rule.matches(&[], "", &files, &[]));
        assert!(rule.matches(&[], "", &files, &files));
    }

    #[test]
    fn inherited_model_labels_fill_only_the_missing_kinds() {
        let inherited = ModelLabels {
            tier: Some("opus".to_owned()),
            effort: Some("medium".to_owned()),
        };
        let mut labels = vec!["tier:light".to_owned()];
        inherited.add_missing_to(&mut labels);
        assert_eq!(labels, ["tier:light", "effort:medium"]);
        assert_eq!(
            ModelLabels::from_labels(&labels),
            ModelLabels {
                tier: Some("light".to_owned()),
                effort: Some("medium".to_owned()),
            }
        );
    }
}
